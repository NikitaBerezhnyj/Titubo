//! The Tracks screen.

use crate::training::unused_name;
use crate::{theme, view};
use eframe::egui::{self, Rect, Sense, Stroke, Ui, Vec2};
use titubo::saving::{SavedTrack, Store};
use titubo::track::{Kind, Piece, Track};

pub struct Tracks {
    store: Store<SavedTrack>,
    saved: Vec<(u32, SavedTrack)>,
    /// The file of the open track, if it has one.
    id: Option<u32>,
    /// The open track as edited.
    draft: SavedTrack,
    /// The open track as its file or preset has it. A new one has neither.
    stored: Option<SavedTrack>,
    /// The piece the preview points out.
    marked: Option<usize>,
    camera: view::Camera,
    problems: Vec<String>,
}

/// How near the pointer must be to a handle, in pixels.
const HANDLE: f32 = 12.0;

enum Change {
    Show(usize),
    Move(usize, usize),
    Copy(usize),
    Remove(usize),
}

impl Tracks {
    /// Opens the track being trained on.
    pub fn new(training: &Track) -> Self {
        let mut tracks = Self {
            store: Store::tracks("save"),
            saved: Vec::new(),
            id: None,
            draft: preset("Mixed", Track::mixed()),
            stored: None,
            marked: None,
            camera: view::Camera::overview(),
            problems: Vec::new(),
        };
        tracks.refresh();
        let saved = tracks.saved.iter().find(|(_, s)| s.track == *training);
        match saved.cloned() {
            Some((id, saved)) => tracks.open(Some(id), saved),
            None if *training == Track::flat() => {
                tracks.open(None, preset("Flat", Track::flat()));
            }
            None => tracks.open(None, preset("Mixed", Track::mixed())),
        }
        tracks
    }

    /// Returns the track to train on when the user picks one.
    pub fn ui(&mut self, ui: &mut Ui, training: &Track) -> Option<Track> {
        let picked = egui::Panel::right("tracks")
            .exact_size(360.0)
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
            .exact_size(280.0)
            .resizable(false)
            .frame(theme::panel())
            .show(ui, |ui| self.pieces(ui));
        egui::CentralPanel::default()
            .frame(egui::Frame::new())
            .show(ui, |ui| self.stage(ui));
        self.fork_preset();
        picked
    }

    fn controls(&mut self, ui: &mut Ui, training: &Track) -> Option<Track> {
        let dirty = self.stored.as_ref() != Some(&self.draft);
        ui.label(theme::title("Tracks"));
        let mut open = None;
        ui.add_enabled_ui(!dirty, |ui| {
            let presets = [("Flat", Track::flat()), ("Mixed", Track::mixed())];
            for (name, track) in presets {
                let current = self.id.is_none() && self.draft.name == name;
                let label = marked_name(name, &track, training);
                if ui.selectable_label(current, label).clicked() {
                    open = Some((None, preset(name, track)));
                }
            }
            for (id, saved) in &self.saved {
                let label = marked_name(&saved.name, &saved.track, training);
                if ui.selectable_label(self.id == Some(*id), label).clicked() {
                    open = Some((Some(*id), saved.clone()));
                }
            }
            if ui.button("New track").clicked() {
                self.start_new();
            }
        });
        if dirty {
            ui.weak("Save or discard the changes to open another track.");
        }
        if let Some((id, saved)) = open {
            self.open(id, saved);
        }

        ui.separator();
        let is_preset = self.is_preset();
        if is_preset {
            ui.strong(&self.draft.name);
            ui.weak("A preset. Changing its pieces makes a new track.");
        } else {
            ui.horizontal(|ui| {
                let label = ui.label("Name");
                ui.text_edit_singleline(&mut self.draft.name)
                    .labelled_by(label.id);
            });
        }

        let refusal = if self.draft.track.pieces.is_empty() {
            Some("A track needs at least one piece.")
        } else if self.draft.name.trim().is_empty() {
            Some("A track needs a name.")
        } else {
            None
        };
        let dirty = self.stored.as_ref() != Some(&self.draft);
        let mut picked = None;
        ui.horizontal_wrapped(|ui| {
            if theme::primary(ui, dirty && refusal.is_none(), "Save").clicked() {
                self.save();
            }
            if ui
                .add_enabled(dirty, egui::Button::new("Discard changes"))
                .clicked()
            {
                self.discard();
            }
            if let Some(id) = self.id {
                ui.menu_button("Delete", |ui| {
                    ui.label(format!("{} will be gone.", self.draft.name));
                    if ui.button("Yes, delete").clicked() {
                        self.delete(id);
                    }
                });
            }
        });
        let trained = self.draft.track == *training;
        if theme::primary(ui, !trained && refusal.is_none(), "Train on this track")
            .on_hover_text("Keeps what the creature learned and starts a new chart")
            .clicked()
            && (!dirty || self.save())
        {
            picked = Some(self.draft.track.clone());
        }
        if trained {
            ui.weak("The creature is training on this track.");
        }
        if let Some(refusal) = refusal {
            ui.colored_label(theme::REFUSED, refusal);
        }
        for problem in &self.problems {
            ui.colored_label(theme::REFUSED, problem);
        }
        picked
    }

    /// The track itself: click a piece to select it, drag its handles to reshape it.
    fn stage(&mut self, ui: &mut Ui) {
        let ground = self.draft.track.ground();
        let marked = self.marked.map(|index| span(&self.draft.track, index));
        let response = view::preview(ui, &ground, marked, &mut self.camera);
        let area = response.rect;
        let screen = self.camera.screen(area);
        let zoom = self.camera.zoom();

        if response.clicked()
            && let Some(at) = response.interact_pointer_pos()
        {
            let origin = screen([0.0, 0.0]).x;
            let x = (at.x - origin) / zoom;
            self.marked = (0..self.draft.track.pieces.len()).find(|&index| {
                let [start, end] = span(&self.draft.track, index);
                (start..end).contains(&x)
            });
        }

        let Some(index) = self.marked else { return };
        let [start, end] = span(&self.draft.track, index);
        let piece = &mut self.draft.track.pieces[index];
        let painter = ui.painter_at(area);
        let handle = |name: &str, x: f32, cursor: egui::CursorIcon| {
            let center = screen([x, ground.height_at(x)]);
            let touch = Rect::from_center_size(center, Vec2::splat(2.0 * HANDLE));
            let response = ui
                .interact(touch, ui.scope_id().with(name), Sense::drag())
                .on_hover_and_drag_cursor(cursor);
            let radius = if response.hovered() || response.dragged() {
                HANDLE
            } else {
                HANDLE - 3.0
            };
            painter.circle(
                center,
                radius,
                theme::SURFACE,
                Stroke::new(3.0, theme::SELECTED),
            );
            response.drag_delta() / zoom
        };
        let length = handle("length", end - 0.01, egui::CursorIcon::ResizeHorizontal).x;
        let mut rise = 0.0;
        if piece.kind != Kind::Flat {
            let middle = (start + end) / 2.0;
            rise = -handle("height", middle, egui::CursorIcon::ResizeVertical).y;
        }
        // A flight of steps lifts its middle by one height for every step below it.
        if matches!(piece.kind, Kind::StepsUp | Kind::StepsDown) {
            let climbed = ground.height_at((start + end) / 2.0) - ground.height_at(start - 0.01);
            let steps = (climbed / piece.height).round();
            rise /= if steps == 0.0 { 1.0 } else { steps };
        }
        if length != 0.0 || rise != 0.0 {
            piece.length += length;
            piece.height += rise;
            *piece = piece.clamped();
        }
    }

    fn pieces(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label("Add");
            for kind in Kind::ALL {
                if ui.button(kind_name(kind)).clicked() {
                    self.add(kind);
                }
            }
        });

        let mut change = None;
        egui::ScrollArea::horizontal()
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.horizontal(|ui| change = self.strip(ui));
            });

        let count = self.draft.track.pieces.len();
        let selected = self.marked.filter(|&index| index < count);
        match selected {
            Some(index) => {
                ui.horizontal_wrapped(|ui| {
                    if resize(ui, &mut self.draft.track.pieces[index]) {
                        self.marked = Some(index);
                    }
                });
                ui.horizontal(|ui| {
                    let earlier = egui::Button::new("Move left");
                    if ui.add_enabled(index > 0, earlier).clicked() {
                        change = Some(Change::Move(index, index - 1));
                    }
                    let later = egui::Button::new("Move right");
                    if ui.add_enabled(index + 1 < count, later).clicked() {
                        change = Some(Change::Move(index, index + 1));
                    }
                    if ui.button("Duplicate").clicked() {
                        change = Some(Change::Copy(index));
                    }
                    let typing = ui.ctx().egui_wants_keyboard_input();
                    let key = !typing && ui.input(|i| i.key_pressed(egui::Key::Delete));
                    if ui.button("Remove").clicked() || key {
                        change = Some(Change::Remove(index));
                    }
                });
            }
            None => {
                ui.label(theme::muted(
                    "Click a piece to change it, here or on the track. Drag pieces to reorder them.",
                ));
            }
        }

        match change {
            Some(Change::Show(index)) => self.show(index),
            Some(Change::Move(from, to)) => {
                let piece = self.draft.track.pieces.remove(from);
                self.draft.track.pieces.insert(to, piece);
                self.show(to);
            }
            Some(Change::Copy(index)) => {
                let piece = self.draft.track.pieces[index];
                self.draft.track.pieces.insert(index + 1, piece);
                self.show(index + 1);
            }
            Some(Change::Remove(index)) => {
                self.draft.track.pieces.remove(index);
                self.marked = None;
            }
            None => {}
        }
    }

    /// The pieces in order, each a chip that can be picked or dragged elsewhere.
    fn strip(&self, ui: &mut Ui) -> Option<Change> {
        let mut change = None;
        let mut chips = Vec::new();
        let mut dropped = None;
        let mut dragging = false;
        for (index, piece) in self.draft.track.pieces.iter().enumerate() {
            let text = format!("{}\n{:.1} m", kind_name(piece.kind), piece.length);
            let chip = egui::Button::selectable(self.marked == Some(index), text)
                .frame_when_inactive(true)
                .sense(Sense::click_and_drag())
                .min_size(egui::vec2(104.0, 58.0));
            let response = ui.add(chip);
            if response.clicked() {
                change = Some(Change::Show(index));
            }
            if response.drag_stopped() {
                dropped = Some(index);
            }
            if response.dragged() {
                dragging = true;
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            }
            chips.push(response.rect);
        }
        let pointer = ui.input(|i| i.pointer.interact_pos());
        let over =
            pointer.and_then(|at| chips.iter().position(|chip| chip.x_range().contains(at.x)));
        if let (Some(from), Some(to)) = (dropped, over)
            && from != to
        {
            change = Some(Change::Move(from, to));
        } else if dragging && let Some(to) = over {
            ui.painter().rect_stroke(
                chips[to],
                10,
                Stroke::new(2.0, theme::ACCENT),
                egui::StrokeKind::Outside,
            );
        }
        change
    }

    fn add(&mut self, kind: Kind) {
        let (length, height) = match kind {
            Kind::Flat => (5.0, 0.0),
            Kind::Hill => (10.0, 0.5),
            Kind::StepsUp | Kind::StepsDown => (4.0, 0.1),
            Kind::Rubble => (6.0, 0.1),
        };
        let count = self.draft.track.pieces.len();
        let at = self.marked.map_or(count, |index| (index + 1).min(count));
        self.draft
            .track
            .pieces
            .insert(at, Piece::new(kind, length, height));
        self.show(at);
    }

    fn show(&mut self, index: usize) {
        self.marked = Some(index);
        let [start, end] = span(&self.draft.track, index);
        let middle = (start + end) / 2.0;
        self.camera
            .look_at(middle, self.draft.track.ground().height_at(middle));
    }

    fn is_preset(&self) -> bool {
        self.id.is_none() && self.stored.is_some()
    }

    /// Presets stay as they are: an edited one becomes a new track.
    fn fork_preset(&mut self) {
        if self.is_preset() && self.stored.as_ref() != Some(&self.draft) {
            self.stored = None;
            self.draft.name = self.new_name();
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
        self.stored = Some(saved.clone());
        self.draft = saved;
        self.marked = None;
        self.camera = view::Camera::overview();
    }

    fn start_new(&mut self) {
        let track = Track {
            pieces: vec![Piece::new(Kind::Flat, 10.0, 0.0)],
        };
        let name = self.new_name();
        self.open(None, SavedTrack { name, track });
        self.stored = None;
    }

    fn discard(&mut self) {
        match self.stored.clone() {
            Some(stored) => self.open(self.id, stored),
            None => self.open(None, preset("Mixed", Track::mixed())),
        }
    }

    /// Returns false when the file could not be written.
    fn save(&mut self) -> bool {
        let id = self.id.unwrap_or_else(|| self.store.free_id());
        self.draft.name = self.draft.name.trim().to_owned();
        if let Err(error) = self.store.save(id, &self.draft) {
            self.problems = vec![format!("Could not save: {error}")];
            return false;
        }
        self.problems.clear();
        self.id = Some(id);
        self.stored = Some(self.draft.clone());
        self.refresh();
        true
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

/// Length and height sliders. Returns true when either changed.
fn resize(ui: &mut Ui, piece: &mut Piece) -> bool {
    let label = ui.label("Length");
    let length = egui::Slider::new(&mut piece.length, piece.kind.length_range())
        .fixed_decimals(1)
        .suffix(" m");
    let mut changed = ui.add(length).labelled_by(label.id).changed();
    if piece.kind != Kind::Flat {
        let label = ui.label("Height");
        let height = egui::Slider::new(&mut piece.height, piece.kind.height_range())
            .fixed_decimals(2)
            .suffix(" m");
        changed |= ui.add(height).labelled_by(label.id).changed();
    }
    changed
}

fn preset(name: &str, track: Track) -> SavedTrack {
    SavedTrack {
        name: name.to_owned(),
        track,
    }
}

/// Where a piece starts and ends along the track.
fn span(track: &Track, index: usize) -> [f32; 2] {
    let start = track.pieces[..index].iter().map(|piece| piece.length).sum();
    [start, start + track.pieces[index].length]
}

fn marked_name(name: &str, track: &Track, training: &Track) -> String {
    if track == training {
        format!("{name} (training)")
    } else {
        name.to_owned()
    }
}

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Flat => "Flat",
        Kind::Hill => "Hill",
        Kind::StepsUp => "Steps up",
        Kind::StepsDown => "Steps down",
        Kind::Rubble => "Rubble",
    }
}
