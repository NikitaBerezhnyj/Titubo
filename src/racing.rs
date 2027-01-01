//! The Race screen.

use crate::{theme, view};
use eframe::egui::{self, Ui};
use titubo::physics::DT;
use titubo::race::{Outcome, RACERS, Race};
use titubo::saving::{Saved, SavedTrack, Store};
use titubo::track::Track;

pub struct Racing {
    creatures: Store,
    tracks: Store<SavedTrack>,
    saved: Vec<(u32, Saved)>,
    /// The presets and the saved tracks, by name.
    choices: Vec<(String, Track)>,
    /// The ids of the creatures entered, in the order they were picked.
    picked: Vec<u32>,
    track: Track,
    race: Option<Race>,
    camera: view::Camera,
    /// Steps owed to real time.
    pending: f32,
    problems: Vec<String>,
}

impl Racing {
    pub fn new() -> Self {
        Self {
            creatures: Store::new("save"),
            tracks: Store::tracks("save"),
            saved: Vec::new(),
            choices: Vec::new(),
            picked: Vec::new(),
            track: Track::mixed(),
            race: None,
            camera: view::Camera::overview(),
            pending: 0.0,
            problems: Vec::new(),
        }
    }

    /// Reads the files again. A race already set up is not affected.
    pub fn refresh(&mut self) {
        let (listed, mut problems) = self.creatures.list();
        self.saved = listed
            .into_iter()
            .filter_map(|(id, _)| Some((id, self.creatures.load(id).ok()?)))
            .collect();
        let saved = &self.saved;
        self.picked.retain(|id| {
            saved
                .iter()
                .any(|(other, s)| other == id && s.brain.is_some())
        });

        self.choices = vec![
            ("Flat".to_owned(), Track::flat()),
            ("Mixed".to_owned(), Track::mixed()),
        ];
        let (listed, broken) = self.tracks.list();
        problems.extend(broken);
        self.choices
            .extend(listed.into_iter().filter_map(|(id, _)| {
                let saved = self.tracks.load(id).ok()?;
                Some((saved.name, saved.track))
            }));
        if !self.choices.iter().any(|(_, track)| *track == self.track) {
            self.track = Track::mixed();
        }
        self.problems = problems;
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        if let Some(race) = &mut self.race
            && !race.is_over()
        {
            self.pending += ui.input(|i| i.stable_dt).min(0.05) / DT;
            while self.pending >= 1.0 {
                race.step();
                self.pending -= 1.0;
            }
            ui.ctx().request_repaint();
        }
        egui::Panel::right("race")
            .exact_size(360.0)
            .resizable(false)
            .frame(theme::panel())
            .show(ui, |ui| {
                if self.race.is_none() {
                    egui::Panel::bottom("start")
                        .frame(egui::Frame::new())
                        .show(ui, |ui| self.start_button(ui));
                }
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        if self.race.is_some() {
                            self.results(ui);
                        } else {
                            self.entry(ui);
                        }
                    });
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::new())
            .show(ui, |ui| match &self.race {
                Some(race) => view::race(ui, race, &mut self.camera),
                None => {
                    view::preview(ui, &self.track.ground(), None, &mut self.camera);
                }
            });
    }

    fn entry(&mut self, ui: &mut Ui) {
        ui.label(theme::title("Race"));
        ui.label(format!(
            "Pick {} to {} saved creatures.",
            RACERS.start(),
            RACERS.end()
        ));
        if self.saved.is_empty() {
            ui.weak("No saved creatures yet. Train one first.");
        }
        let full = self.picked.len() == *RACERS.end();
        for (id, saved) in &self.saved {
            let mut entered = self.picked.contains(id);
            let trained = saved.brain.is_some();
            let label = if trained {
                format!("{} (generation {})", saved.name, saved.generations)
            } else {
                format!("{} (not trained yet)", saved.name)
            };
            let enabled = trained && (entered || !full);
            if theme::checkbox(ui, enabled, &mut entered, &label).changed() {
                if entered {
                    self.picked.push(*id);
                } else {
                    self.picked.retain(|other| other != id);
                }
            }
        }

        ui.separator();
        ui.heading("Track");
        for (name, track) in &self.choices {
            if ui.selectable_label(self.track == *track, name).clicked() {
                self.track = track.clone();
                self.camera = view::Camera::overview();
            }
        }
    }

    fn start_button(&mut self, ui: &mut Ui) {
        let enough = RACERS.contains(&self.picked.len());
        if theme::primary(ui, enough, "Start race").clicked() {
            self.start();
        }
        if !enough {
            ui.label(theme::muted("Pick at least two creatures."));
        }
        for problem in &self.problems {
            ui.colored_label(theme::REFUSED, problem);
        }
    }

    fn results(&mut self, ui: &mut Ui) {
        let Some(race) = &self.race else { return };
        let ranking = race.ranking();
        let first = &race.racers()[ranking[0]];
        if !race.is_over() {
            ui.heading("Racing");
        } else if matches!(first.outcome(), Outcome::Finished(_)) {
            ui.heading(format!("{} wins", first.name()));
        } else {
            ui.heading("Nobody finished");
        }
        ui.label(format!(
            "{:.1} s of {:.0} s",
            race.elapsed(),
            race.time_limit()
        ));
        ui.separator();
        egui::Grid::new("results").num_columns(3).show(ui, |ui| {
            for (place, &index) in ranking.iter().enumerate() {
                let racer = &race.racers()[index];
                ui.label(format!("{}.", place + 1));
                ui.colored_label(theme::RACERS[index], racer.name());
                let mut result = match racer.outcome() {
                    Outcome::Finished(seconds) => format!("{seconds:.2} s"),
                    Outcome::Reached(meters) => format!("{:.1} m", meters.max(0.0)),
                    Outcome::Broken => "broke apart".to_owned(),
                };
                if racer.fallen() && matches!(racer.outcome(), Outcome::Reached(_)) {
                    result.push_str(", fell");
                }
                ui.label(result);
                ui.end_row();
            }
        });

        ui.separator();
        ui.toggle_value(&mut self.camera.follow, "Follow the leader")
            .on_hover_text("Scroll to zoom, drag to pan");
        if theme::primary(ui, true, "New race").clicked() {
            self.race = None;
            self.camera = view::Camera::overview();
            self.refresh();
        }
    }

    /// Enters the picked creatures as their files are now.
    fn start(&mut self) {
        self.refresh();
        let entrants: Vec<Saved> = self
            .picked
            .iter()
            .filter_map(|id| self.saved.iter().find(|(other, _)| other == id))
            .map(|(_, saved)| saved.clone())
            .collect();
        match Race::new(&entrants, &self.track) {
            Ok(race) => {
                self.race = Some(race);
                self.camera = view::Camera::default();
                self.pending = 0.0;
            }
            Err(refused) => {
                self.race = None;
                self.problems.push(refused.to_string());
            }
        }
    }
}
