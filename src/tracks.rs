//! The Tracks screen.

use crate::training::unused_name;
use crate::{theme, view};
use eframe::egui::{self, Ui};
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

enum Change {
    Show(usize),
    Earlier(usize),
    Later(usize),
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
            .exact_size((ui.available_height() * 0.5).max(320.0))
            .resizable(false)
            .frame(theme::panel())
            .show(ui, |ui| self.pieces(ui));
        egui::CentralPanel::default()
            .frame(egui::Frame::new())
            .show(ui, |ui| {
                let ground = self.draft.track.ground();
                let marked = self.marked.map(|index| span(&self.draft.track, index));
                view::preview(ui, &ground, marked, &mut self.camera);
            });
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

    fn pieces(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label("Add a piece:");
            for kind in Kind::ALL {
                if ui.button(kind_name(kind)).clicked() {
                    self.add(kind);
                }
            }
        });
        ui.weak("Scroll over the preview to zoom, drag to pan. Click a piece to find it.");
        ui.separator();

        let count = self.draft.track.pieces.len();
        let mut change = None;
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                for (index, piece) in self.draft.track.pieces.iter_mut().enumerate() {
                    ui.push_id(index, |ui| {
                        let wide = ui.available_width() > 900.0;
                        let name = format!("{}. {}", index + 1, kind_name(piece.kind));
                        let marked = self.marked == Some(index);
                        let mut resized = false;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().slider_width = 110.0;
                            let label = egui::Button::selectable(marked, name);
                            if ui.add_sized([130.0, 44.0], label).clicked() {
                                change = Some(Change::Show(index));
                            }
                            let up = egui::Button::new("Up");
                            if ui.add_enabled(index > 0, up).clicked() {
                                change = Some(Change::Earlier(index));
                            }
                            let down = egui::Button::new("Down");
                            if ui.add_enabled(index + 1 < count, down).clicked() {
                                change = Some(Change::Later(index));
                            }
                            if ui.button("Remove").clicked() {
                                change = Some(Change::Remove(index));
                            }
                            if wide {
                                resized = resize(ui, piece);
                            }
                        });
                        if !wide {
                            ui.horizontal(|ui| resized = resize(ui, piece));
                        }
                        if resized {
                            self.marked = Some(index);
                        }
                    });
                }
            });
        match change {
            Some(Change::Show(index)) => self.show(index),
            Some(Change::Earlier(index)) => {
                self.draft.track.pieces.swap(index, index - 1);
                self.show(index - 1);
            }
            Some(Change::Later(index)) => {
                self.draft.track.pieces.swap(index, index + 1);
                self.show(index + 1);
            }
            Some(Change::Remove(index)) => {
                self.draft.track.pieces.remove(index);
                self.marked = None;
            }
            None => {}
        }
        self.fork_preset();
    }

    fn add(&mut self, kind: Kind) {
        let (length, height) = match kind {
            Kind::Flat => (5.0, 0.0),
            Kind::Hill => (10.0, 0.5),
            Kind::StepsUp | Kind::StepsDown => (4.0, 0.1),
            Kind::Rubble => (6.0, 0.1),
        };
        self.draft
            .track
            .pieces
            .push(Piece::new(kind, length, height));
        self.show(self.draft.track.pieces.len() - 1);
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
