//! The Tracks screen.

use crate::theme;
use crate::track_stage::{Stage, kind_name, new_piece, profile};
use crate::training::unused_name;
use eframe::egui::{self, Align2, FontId, Key, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use titubo::saving::{SavedTrack, Store};
use titubo::track::{Kind, Track};

/// Every change is written as soon as the mouse is let go, so there is nothing to save by hand.
pub struct Tracks {
    store: Store<SavedTrack>,
    saved: Vec<(u32, SavedTrack)>,
    /// The file of the open track. Presets have none.
    id: Option<u32>,
    /// The open track as edited.
    draft: SavedTrack,
    /// The open track as last written, or the preset as built in.
    stored: SavedTrack,
    /// Earlier shapes of the open track, newest last.
    history: Vec<Track>,
    /// The preset the open track was copied from by editing it.
    origin: Option<SavedTrack>,
    stage: Stage,
    problems: Vec<String>,
}

impl Tracks {
    /// Opens the track being trained on.
    pub fn new(training: &Track) -> Self {
        let mixed = preset("Mixed", Track::mixed());
        let mut tracks = Self {
            store: Store::tracks("save"),
            saved: Vec::new(),
            id: None,
            draft: mixed.clone(),
            stored: mixed,
            history: Vec::new(),
            origin: None,
            stage: Stage::default(),
            problems: Vec::new(),
        };
        tracks.refresh();
        let saved = tracks.saved.iter().find(|(_, s)| s.track == *training);
        if let Some((id, saved)) = saved.cloned() {
            tracks.open(Some(id), saved);
        } else if *training == Track::flat() {
            tracks.open(None, preset("Flat", Track::flat()));
        }
        tracks
    }

    /// Returns the track to train on when the user picks one.
    pub fn ui(&mut self, ui: &mut Ui, training: &Track) -> Option<Track> {
        self.keys(ui);
        let picked = egui::Panel::right("tracks")
            .exact_size(320.0)
            .resizable(false)
            .frame(theme::panel())
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| self.controls(ui, training))
                    .inner
            })
            .inner;
        egui::Panel::bottom("pieces")
            .exact_size(244.0)
            .resizable(false)
            .frame(theme::panel())
            .show(ui, |ui| {
                self.palette(ui);
                self.inspector(ui);
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::new())
            .show(ui, |ui| {
                let area = ui.available_rect_before_wrap();
                self.stage.ui(ui, &mut self.draft.track);
                self.toolbar(ui, area);
            });
        if !ui.input(|i| i.pointer.any_down()) {
            self.settle();
        }
        picked
    }

    fn keys(&mut self, ui: &mut Ui) {
        // A drag in progress points at a piece by its index.
        if ui.ctx().egui_wants_keyboard_input() || ui.input(|i| i.pointer.any_down()) {
            return;
        }
        let (delete, undo) = ui.input_mut(|i| {
            (
                i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace),
                i.consume_key(egui::Modifiers::COMMAND, Key::Z),
            )
        });
        if delete {
            self.remove();
        }
        if undo {
            self.undo();
        }
    }

    fn controls(&mut self, ui: &mut Ui, training: &Track) -> Option<Track> {
        ui.label(theme::title("Tracks"));
        let mut open = None;
        for (name, track) in [("Flat", Track::flat()), ("Mixed", Track::mixed())] {
            let current = self.id.is_none() && self.draft.name == name;
            if row(ui, name, &track, current, track == *training) {
                open = Some((None, preset(name, track)));
            }
        }
        for (id, saved) in &self.saved {
            let current = self.id == Some(*id);
            let shown = if current { &self.draft } else { saved };
            let trained = shown.track == *training;
            if row(ui, &shown.name, &shown.track, current, trained) {
                open = Some((Some(*id), saved.clone()));
            }
        }
        if ui.button("New track").clicked() {
            self.start_new();
        }
        if let Some((id, saved)) = open
            && (id != self.id || saved.name != self.stored.name)
        {
            self.open(id, saved);
        }

        ui.separator();
        match self.id {
            None => {
                ui.label(theme::muted(
                    "A preset stays as it is. Change it and you get a copy of your own.",
                ));
            }
            Some(id) => {
                let label = ui.label("Name");
                ui.horizontal(|ui| {
                    let name = egui::TextEdit::singleline(&mut self.draft.name)
                        .desired_width(ui.available_width() - 90.0);
                    let field = ui.add(name).labelled_by(label.id);
                    if field.lost_focus() && self.draft.name.trim().is_empty() {
                        self.draft.name = self.stored.name.clone();
                    }
                    ui.menu_button("Delete", |ui| {
                        ui.label(format!("{} will be gone.", self.stored.name));
                        if ui.button("Yes, delete").clicked() {
                            self.delete(id);
                        }
                    });
                });
            }
        }

        let mut picked = None;
        let trained = self.draft.track == *training;
        if theme::primary(ui, !trained, "Train on this track")
            .on_hover_text("Keeps what the creature learned and starts a new chart")
            .clicked()
        {
            picked = Some(self.draft.track.clone());
        }
        if trained {
            ui.weak("The creature is training on this track.");
        }
        for problem in &self.problems {
            ui.colored_label(theme::REFUSED, problem);
        }
        picked
    }

    /// The kinds of piece: click one to add it after the picked piece, or drag it into place.
    fn palette(&mut self, ui: &mut Ui) {
        self.stage.offered = false;
        ui.horizontal(|ui| {
            ui.label("Add");
            let width = ((ui.available_width() - 4.0 * 10.0) / 5.0).min(124.0);
            for kind in Kind::ALL {
                let (area, response) =
                    ui.allocate_exact_size(vec2(width, 66.0), Sense::click_and_drag());
                let response = response.on_hover_cursor(egui::CursorIcon::Grab);
                let stroke = if response.hovered() || response.has_focus() {
                    Stroke::new(1.5, theme::ACCENT)
                } else {
                    Stroke::new(1.0, theme::BORDER)
                };
                let painter = ui.painter();
                painter.rect(area, 10, theme::BACKGROUND, stroke, StrokeKind::Inside);
                let shape = Track {
                    pieces: vec![new_piece(kind)],
                };
                let drawing = Rect::from_center_size(
                    area.center() - vec2(0.0, 11.0),
                    vec2(area.width() - 28.0, 18.0),
                );
                profile(painter, drawing, &shape, theme::GROUND_EDGE);
                painter.text(
                    pos2(area.center().x, area.bottom() - 8.0),
                    Align2::CENTER_BOTTOM,
                    kind_name(kind),
                    FontId::proportional(15.0),
                    theme::INK,
                );
                response.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, true, kind_name(kind))
                });

                if response.clicked() {
                    let at = self.stage.insertion(self.draft.track.pieces.len());
                    self.stage
                        .insert(&mut self.draft.track, at, new_piece(kind));
                }
                self.stage.offered |= response.hovered() && !response.dragged();
                if response.dragged() || response.drag_stopped() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                    self.stage.incoming = Some((kind, response.drag_stopped()));
                }
            }
        });
    }

    /// Exact sizes of the picked piece.
    fn inspector(&mut self, ui: &mut Ui) {
        ui.add_space(6.0);
        let count = self.draft.track.pieces.len();
        let Some(index) = self.stage.selected.filter(|&index| index < count) else {
            ui.label(theme::muted(
                "Pick a piece on the track to change it. Drag a block to move it, \
                 its right edge to stretch it, the round handle to raise it.",
            ));
            return;
        };
        let piece = &mut self.draft.track.pieces[index];
        ui.horizontal(|ui| {
            let label = ui.label("Length");
            let length = egui::Slider::new(&mut piece.length, piece.kind.length_range())
                .fixed_decimals(1)
                .suffix(" m");
            ui.add(length).labelled_by(label.id);
            if piece.kind != Kind::Flat {
                ui.add_space(12.0);
                let label = ui.label("Height");
                let height = egui::Slider::new(&mut piece.height, piece.kind.height_range())
                    .fixed_decimals(2)
                    .suffix(" m");
                ui.add(height).labelled_by(label.id);
            }
        });
        let (mut copy, mut remove) = (false, false);
        ui.horizontal(|ui| {
            ui.strong(format!(
                "{}, {} of {count}",
                kind_name(piece.kind),
                index + 1
            ));
            ui.add_space(12.0);
            copy = ui.button("Duplicate").clicked();
            remove = ui
                .add_enabled(count > 1, egui::Button::new("Remove"))
                .on_hover_text("Delete")
                .clicked();
        });
        if copy {
            let piece = self.draft.track.pieces[index];
            self.stage.insert(&mut self.draft.track, index + 1, piece);
        }
        if remove {
            self.remove();
        }
    }

    /// Buttons over the top right corner of the stage.
    fn toolbar(&mut self, ui: &mut Ui, area: Rect) {
        let corner = Rect::from_min_max(
            pos2(area.right() - 300.0, area.top() + 12.0),
            pos2(area.right() - 12.0, area.top() + 56.0),
        );
        let layout = egui::Layout::right_to_left(egui::Align::Center);
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(corner).layout(layout),
            |ui| {
                let whole = egui::Button::new("Whole track").fill(theme::SURFACE);
                if ui
                    .add_enabled(!self.stage.is_fitted(), whole)
                    .on_hover_text("Scroll to zoom, drag the sky or the ground to pan")
                    .clicked()
                {
                    self.stage.fit();
                }
                let undo = egui::Button::new("Undo").fill(theme::SURFACE);
                if ui
                    .add_enabled(!self.history.is_empty(), undo)
                    .on_hover_text("Ctrl+Z")
                    .clicked()
                {
                    self.undo();
                }
            },
        );
    }

    fn remove(&mut self) {
        let pieces = &mut self.draft.track.pieces;
        let Some(index) = self.stage.selected.filter(|&i| i < pieces.len()) else {
            return;
        };
        // A track needs at least one piece.
        if pieces.len() > 1 {
            pieces.remove(index);
            self.stage.selected = Some(index.min(pieces.len() - 1));
        }
    }

    /// Records and writes what changed since the last time. An edited preset becomes a new track.
    fn settle(&mut self) {
        if self.draft == self.stored || self.draft.name.trim().is_empty() {
            return;
        }
        if self.draft.track != self.stored.track {
            self.history.push(self.stored.track.clone());
        }
        if self.id.is_none() {
            self.origin = Some(self.stored.clone());
            self.draft.name = self.new_name();
        }
        self.write();
    }

    fn write(&mut self) {
        let id = self.id.unwrap_or_else(|| self.store.free_id());
        self.stored = self.draft.clone();
        if let Err(error) = self.store.save(id, &self.draft) {
            self.problems = vec![format!("Could not save: {error}")];
            return;
        }
        self.problems.clear();
        self.id = Some(id);
        self.refresh();
    }

    fn undo(&mut self) {
        let Some(track) = self.history.pop() else {
            return;
        };
        let count = track.pieces.len();
        self.stage.selected = self.stage.selected.filter(|&index| index < count);
        self.draft.track = track;
        // Undoing the first change to a preset takes the copy away again.
        if self.history.is_empty()
            && let Some(origin) = self.origin.take()
            && let Some(id) = self.id
        {
            let selected = self.stage.selected;
            self.delete(id);
            self.open(None, origin);
            self.stage.selected = selected;
        } else {
            self.write();
        }
    }

    fn new_name(&self) -> String {
        let taken: Vec<_> = self
            .saved
            .iter()
            .map(|(id, saved)| (*id, saved.name.clone()))
            .collect();
        unused_name("Track", &taken)
    }

    fn open(&mut self, id: Option<u32>, saved: SavedTrack) {
        self.id = id;
        self.stored = saved.clone();
        self.draft = saved;
        self.history.clear();
        self.origin = None;
        self.stage = Stage::default();
    }

    fn start_new(&mut self) {
        let track = Track {
            pieces: vec![new_piece(Kind::Flat)],
        };
        let name = self.new_name();
        self.open(None, SavedTrack { name, track });
        self.write();
    }

    fn delete(&mut self, id: u32) {
        if let Err(error) = self.store.delete(id) {
            self.problems = vec![format!("Could not delete: {error}")];
            return;
        }
        self.open(None, preset("Mixed", Track::mixed()));
        self.refresh();
    }

    fn refresh(&mut self) {
        let (listed, problems) = self.store.list();
        self.problems.extend(problems);
        self.saved = listed
            .into_iter()
            .filter_map(|(id, _)| Some((id, self.store.load(id).ok()?)))
            .collect();
    }
}

/// One track in the list: its name, its shape and whether the creature trains on it.
fn row(ui: &mut Ui, name: &str, track: &Track, current: bool, trained: bool) -> bool {
    let (area, response) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, current, name));
    let (fill, stroke) = if current {
        (theme::ACCENT_SOFT, Stroke::new(1.5, theme::ACCENT))
    } else if response.hovered() || response.has_focus() {
        (theme::BACKGROUND, Stroke::new(1.0, theme::ACCENT))
    } else {
        (theme::SURFACE, Stroke::new(1.0, theme::BORDER))
    };
    let painter = ui.painter_at(area);
    painter.rect(area, 10, fill, stroke, StrokeKind::Inside);
    let inner = area.shrink2(vec2(14.0, 8.0));
    let shape = Rect::from_min_max(pos2(inner.right() - 100.0, inner.top() + 6.0), inner.max);
    profile(
        &painter,
        shape.translate(vec2(0.0, -3.0)),
        track,
        theme::GROUND_EDGE,
    );
    let text = painter.with_clip_rect(inner.with_max_x(shape.left() - 8.0));
    let middle = if trained { -9.0 } else { 0.0 };
    text.text(
        pos2(inner.left(), area.center().y + middle),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(17.0),
        theme::INK,
    );
    if trained {
        text.text(
            pos2(inner.left(), area.center().y + 11.0),
            Align2::LEFT_CENTER,
            "training",
            FontId::proportional(14.0),
            theme::ACCENT,
        );
    }
    response.clicked()
}

fn preset(name: &str, track: Track) -> SavedTrack {
    SavedTrack {
        name: name.to_owned(),
        track,
    }
}
