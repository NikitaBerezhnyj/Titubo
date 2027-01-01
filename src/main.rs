#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod drawing;
mod theme;
mod tracks;
mod training;
mod view;

use drawing::Drawing;
use eframe::egui;
use tracks::Tracks;
use training::Training;

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Training,
    Build,
    Tracks,
    Race,
}

struct App {
    screen: Screen,
    training: Training,
    drawing: Drawing,
    tracks: Tracks,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::top("tabs").show(ui, |ui| {
            ui.horizontal(|ui| {
                for (screen, name) in [
                    (Screen::Training, "Training"),
                    (Screen::Build, "Build"),
                    (Screen::Tracks, "Tracks"),
                    (Screen::Race, "Race"),
                ] {
                    ui.selectable_value(&mut self.screen, screen, name);
                }
            });
        });
        match self.screen {
            Screen::Training => self.training.ui(ui),
            Screen::Build => {
                if let Some(creature) = self.drawing.ui(ui) {
                    self.training.train(creature);
                    self.screen = Screen::Training;
                }
            }
            Screen::Tracks => {
                if let Some(track) = self.tracks.ui(ui, self.training.track()) {
                    self.training.set_track(&track);
                    self.screen = Screen::Training;
                }
            }
            Screen::Race => {
                egui::CentralPanel::default().show(ui, |_| {});
            }
        }
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([1100.0, 680.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Titubo",
        options,
        Box::new(|context| {
            theme::apply(&context.egui_ctx);
            let training = Training::new();
            Ok(Box::new(App {
                screen: Screen::Training,
                tracks: Tracks::new(training.track()),
                training,
                drawing: Drawing::default(),
            }))
        }),
    )
}
