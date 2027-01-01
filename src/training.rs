use crate::{theme, view};
use eframe::egui::{self, Ui};
use std::time::{Duration, Instant};
use titubo::creature::{Creature, Skeleton};
use titubo::physics::DT;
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
}

impl Training {
    pub fn new() -> Self {
        let creature = Creature::straight(Skeleton::biped());
        Self {
            trainer: start(&creature),
            creature,
            camera: view::Camera::default(),
            speed: 1,
            paused: false,
            pending: 0.0,
        }
    }

    /// Whether training this creature would discard something learned.
    pub fn would_forget(&self, creature: &Creature) -> bool {
        creature.skeleton != self.creature.skeleton && !self.trainer.history().is_empty()
    }

    /// Takes over a creature, keeping what was learned if only its strokes differ.
    /// The skeleton must be valid.
    pub fn train(&mut self, creature: Creature) {
        if creature.skeleton == self.creature.skeleton {
            self.creature = creature;
        } else {
            self.restart(creature);
        }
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
        while self.pending >= 1.0 && started.elapsed() < BUDGET {
            let steps = (self.pending as usize).min(CHUNK);
            self.trainer.advance(steps);
            self.pending -= steps as f32;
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
                    self.restart(Creature::straight(skeleton));
                }
            }
        });
        if Skeleton::presets()
            .iter()
            .all(|(_, skeleton)| *skeleton != self.creature.skeleton)
        {
            ui.label("Training the creature you drew.");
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
        ui.heading(format!("Generation {}", self.trainer.history().len() + 1));
        ui.label(format!("{walking} of {POPULATION} still going"));
        ui.label(format!("Leader: {leader:.1} m"));

        ui.separator();
        self.chart(ui);

        ui.separator();
        ui.menu_button("Restart training", |ui| {
            ui.label("Everything this creature has learned will be lost.");
            if ui.button("Yes, start over").clicked() {
                self.restart(self.creature.clone());
            }
        });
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

    fn restart(&mut self, creature: Creature) {
        self.trainer = start(&creature);
        self.creature = creature;
        self.camera = view::Camera::default();
        self.pending = 0.0;
    }
}

fn start(creature: &Creature) -> Trainer {
    let skeleton = creature.skeleton.clone();
    Trainer::new(skeleton, &Track::mixed(), fastrand::u64(..)).expect("the creature is valid")
}
