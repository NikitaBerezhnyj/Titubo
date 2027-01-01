use crate::{theme, view};
use eframe::egui::{self, Ui};
use std::time::{Duration, Instant};
use titubo::creature::{Creature, Skeleton};
use titubo::physics::DT;
use titubo::saving::{Saved, Store};
use titubo::track::Track;
use titubo::trainer::{POPULATION, Trainer};

/// Time a frame may spend simulating, so that high speeds cannot freeze the window.
const BUDGET: Duration = Duration::from_millis(10);
/// Steps per call to the trainer, which starts its threads anew each time.
const CHUNK: usize = 8;

pub struct Training {
    creature: Creature,
    trainer: Trainer,
    camera: view::Camera,
    speed: u32,
    paused: bool,
    /// Steps owed to real time.
    pending: f32,
    store: Store,
    /// The file of the current creature, once it has one.
    id: Option<u32>,
    name: String,
    /// The id and name of every saved creature.
    saved: Vec<(u32, String)>,
    /// The saved creature being renamed, and its new name so far.
    renaming: Option<(u32, String)>,
    /// What went wrong with the files.
    problems: Vec<String>,
}

impl Training {
    /// Resumes the creature trained last, or starts the biped.
    pub fn new() -> Self {
        let creature = Creature::straight(Skeleton::biped());
        let mut training = Self {
            trainer: start(&creature, &Track::mixed()),
            creature,
            camera: view::Camera::default(),
            speed: 1,
            paused: false,
            pending: 0.0,
            store: Store::new("save"),
            id: None,
            name: "Biped".to_owned(),
            saved: Vec::new(),
            renaming: None,
            problems: Vec::new(),
        };
        match training.store.current() {
            Ok(Some((id, saved))) => training.resume(id, saved),
            Ok(None) => {}
            Err(problem) => training.problems.push(problem),
        }
        training.refresh();
        training
    }

    /// Takes over a drawn creature, keeping what was learned if only its strokes differ.
    /// The skeleton must be valid.
    pub fn train(&mut self, creature: Creature) {
        if creature.skeleton == self.creature.skeleton {
            self.creature = creature;
        } else {
            self.begin(creature, "Creature");
        }
        self.save();
    }

    pub fn track(&self) -> &Track {
        self.trainer.track()
    }

    /// Keeps the brain; on a different track the chart starts over.
    pub fn set_track(&mut self, track: &Track) {
        if track == self.trainer.track() {
            return;
        }
        let saved = Saved::new(self.name.clone(), self.creature.clone(), &self.trainer);
        self.trainer = saved
            .trainer(track, fastrand::u64(..))
            .expect("the creature is valid");
        self.camera = view::Camera::default();
        self.pending = 0.0;
        self.save();
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        let space =
            !ui.ctx().egui_wants_keyboard_input() && ui.input(|i| i.key_pressed(egui::Key::Space));
        if space {
            self.paused = !self.paused;
        }
        if !self.paused {
            self.simulate(ui.input(|i| i.stable_dt));
            ui.ctx().request_repaint();
        }
        egui::Panel::right("training")
            .exact_size(320.0)
            .resizable(false)
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| self.controls(ui));
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::new())
            .show(ui, |ui| {
                let hurry = self.speed as f32;
                view::training(ui, &self.trainer, &self.creature, &mut self.camera, hurry);
            });
    }

    fn simulate(&mut self, seconds: f32) {
        self.pending += seconds.min(0.05) / DT * self.speed as f32;
        let started = Instant::now();
        let mut finished = false;
        while self.pending >= 1.0 && started.elapsed() < BUDGET {
            let steps = (self.pending as usize).min(CHUNK);
            finished |= self.trainer.advance(steps);
            self.pending -= steps as f32;
        }
        if finished {
            self.save();
        }
        // What did not fit in the budget is dropped rather than piled up.
        self.pending %= 1.0;
    }

    fn controls(&mut self, ui: &mut Ui) {
        ui.heading("Creature");
        ui.horizontal_wrapped(|ui| {
            for (name, skeleton) in Skeleton::presets() {
                // Picking the current one again must not erase its training.
                let current = self.creature.skeleton == skeleton;
                if ui.selectable_label(current, name).clicked() && !current {
                    self.begin(Creature::straight(skeleton), name);
                }
            }
        });
        ui.label(format!("Training: {}", self.name));
        for problem in &self.problems {
            ui.colored_label(theme::REFUSED, problem);
        }

        ui.separator();
        ui.horizontal(|ui| {
            let pause = if self.paused { "Resume" } else { "Pause" };
            if ui.button(pause).on_hover_text("Space").clicked() {
                self.paused = !self.paused;
            }
            let label = ui.label("Speed");
            let slider = egui::Slider::new(&mut self.speed, 1..=100)
                .logarithmic(true)
                .suffix("×");
            ui.add(slider).labelled_by(label.id);
        });
        ui.toggle_value(&mut self.camera.follow, "Follow the leader")
            .on_hover_text("Scroll to zoom, drag to pan");

        ui.separator();
        let attempts = self.trainer.attempts();
        let walking = attempts.iter().filter(|a| !a.is_over()).count();
        let leader = attempts[self.trainer.leader()].distance();
        ui.heading(format!("Generation {}", self.trainer.generations() + 1));
        ui.label(format!("{walking} of {POPULATION} still going"));
        ui.label(format!("Leader: {leader:.1} m"));

        ui.separator();
        self.chart(ui);

        ui.separator();
        ui.menu_button("Restart training", |ui| {
            ui.label("Everything this creature has learned will be lost.");
            if ui.button("Yes, start over").clicked() {
                self.restart(self.creature.clone());
                if self.id.is_some() {
                    self.save();
                }
            }
        });

        ui.separator();
        self.saved_list(ui);
    }

    fn saved_list(&mut self, ui: &mut Ui) {
        ui.heading("Saved creatures");
        if self.saved.is_empty() {
            ui.weak("A creature is saved here after its first generation.");
        }
        let (mut load, mut delete, mut rename) = (None, None, false);
        for (id, name) in &self.saved {
            let id = *id;
            ui.push_id(id, |ui| {
                if let Some((_, new_name)) = self.renaming.as_mut().filter(|r| r.0 == id) {
                    let mut cancel = false;
                    ui.horizontal(|ui| {
                        let field = egui::TextEdit::singleline(new_name).desired_width(160.0);
                        let entered = ui.add(field).lost_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        let named = !new_name.trim().is_empty();
                        let ok = ui.add_enabled(named, egui::Button::new("OK")).clicked();
                        rename = named && (ok || entered);
                        cancel = ui.button("Cancel").clicked();
                    });
                    if cancel {
                        self.renaming = None;
                    }
                    return;
                }
                let current = self.id == Some(id);
                ui.horizontal_wrapped(|ui| {
                    if current {
                        ui.strong(name);
                    } else {
                        ui.label(name);
                    }
                    let button = egui::Button::new("Load");
                    if ui.add_enabled(!current, button).clicked() {
                        load = Some(id);
                    }
                    if ui.button("Rename").clicked() {
                        self.renaming = Some((id, name.clone()));
                    }
                    ui.menu_button("Delete", |ui| {
                        ui.label(format!("{name} and what it learned will be gone."));
                        if ui.button("Yes, delete").clicked() {
                            delete = Some(id);
                        }
                    });
                });
            });
        }
        if rename {
            self.rename();
        }
        if let Some(id) = load {
            self.load(id);
        }
        if let Some(id) = delete {
            self.delete(id);
        }
    }

    fn chart(&self, ui: &mut Ui) {
        ui.label("Best distance per generation");
        let history = self.trainer.history();
        let Some(latest) = history.last() else {
            ui.weak("The chart appears after the first generation.");
            return;
        };
        ui.label(format!("Last generation: {latest:.1} m"));
        let points: Vec<[f64; 2]> = history
            .iter()
            .enumerate()
            .map(|(index, &meters)| [(index + 1) as f64, f64::from(meters)])
            .collect();
        egui_plot::Plot::new("history")
            .height(200.0)
            .include_x(1.0)
            .include_x(10.0)
            .include_y(0.0)
            .include_y(5.0)
            // The default spacing hides every generation number in a panel this narrow.
            .custom_x_axes(vec![
                egui_plot::AxisHints::new_x()
                    .label("generation")
                    .label_spacing(20.0..=40.0),
            ])
            .y_axis_label("meters")
            .allow_drag(false)
            .allow_zoom(false)
            .allow_scroll(false)
            .show(ui, |plot| {
                let line = egui_plot::Line::new("meters", points);
                plot.line(line.color(theme::LEADER).width(2.0));
            });
    }

    /// Switches to a creature that has no file yet.
    fn begin(&mut self, creature: Creature, name: &str) {
        self.restart(creature);
        self.id = None;
        self.name = name.to_owned();
    }

    fn resume(&mut self, id: u32, saved: Saved) {
        self.trainer = saved
            .trainer(&saved.track, fastrand::u64(..))
            .expect("loading checks the creature");
        self.creature = saved.creature;
        self.id = Some(id);
        self.name = saved.name;
        self.camera = view::Camera::default();
        self.pending = 0.0;
    }

    fn save(&mut self) {
        let new = self.id.is_none();
        let id = self.id.unwrap_or_else(|| self.store.free_id());
        if new {
            self.name = unused_name(&self.name, &self.saved);
        }
        let saved = Saved::new(self.name.clone(), self.creature.clone(), &self.trainer);
        if let Err(error) = self.store.save(id, &saved) {
            self.report(format!("Could not save: {error}"));
        } else if new {
            self.id = Some(id);
            self.remember_current(id);
            self.refresh();
        }
    }

    fn load(&mut self, id: u32) {
        match self.store.load(id) {
            Ok(saved) => {
                self.resume(id, saved);
                self.remember_current(id);
            }
            Err(problem) => {
                self.report(problem);
                self.refresh();
            }
        }
    }

    fn rename(&mut self) {
        let Some((id, name)) = self.renaming.take() else {
            return;
        };
        let name = name.trim().to_owned();
        if self.id == Some(id) {
            self.name = name;
            self.save();
        } else {
            match self.store.load(id) {
                Ok(mut saved) => {
                    saved.name = name;
                    if let Err(error) = self.store.save(id, &saved) {
                        self.report(format!("Could not rename: {error}"));
                    }
                }
                Err(problem) => self.report(problem),
            }
        }
        self.refresh();
    }

    fn delete(&mut self, id: u32) {
        if let Err(error) = self.store.delete(id) {
            self.report(format!("Could not delete: {error}"));
        } else if self.id == Some(id) {
            // Training on would bring the file back with the next generation.
            self.begin(Creature::straight(Skeleton::biped()), "Biped");
        }
        self.refresh();
    }

    fn remember_current(&mut self, id: u32) {
        if let Err(error) = self.store.set_current(id) {
            self.report(format!("Could not save: {error}"));
        }
    }

    fn refresh(&mut self) {
        let (saved, problems) = self.store.list();
        self.saved = saved;
        for problem in problems {
            self.report(problem);
        }
    }

    /// A failing autosave repeats every generation, so the same text is shown once.
    fn report(&mut self, problem: String) {
        if !self.problems.contains(&problem) {
            self.problems.push(problem);
        }
    }

    fn restart(&mut self, creature: Creature) {
        self.trainer = start(&creature, self.trainer.track());
        self.creature = creature;
        self.camera = view::Camera::default();
        self.pending = 0.0;
    }
}

/// The name, numbered if a saved creature already has it.
pub fn unused_name(name: &str, saved: &[(u32, String)]) -> String {
    let taken = |candidate: &str| saved.iter().any(|(_, other)| other == candidate);
    std::iter::once(name.to_owned())
        .chain((2..).map(|number| format!("{name} {number}")))
        .find(|candidate| !taken(candidate))
        .expect("the numbers do not run out")
}

fn start(creature: &Creature, track: &Track) -> Trainer {
    let skeleton = creature.skeleton.clone();
    Trainer::new(skeleton, track, fastrand::u64(..)).expect("the creature is valid")
}
