#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod creatures;
mod drawing;
mod racing;
mod theme;
mod track_stage;
mod tracks;
mod training;
mod view;

use creatures::Creatures;
use eframe::egui;
use racing::Racing;
use tracks::Tracks;
use training::Training;

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Creatures,
    Training,
    Tracks,
    Race,
}

struct App {
    screen: Screen,
    training: Training,
    creatures: Creatures,
    tracks: Tracks,
    racing: Racing,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let bar = theme::panel().inner_margin(egui::Margin::symmetric(24, 12));
        egui::Panel::top("tabs").frame(bar).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(theme::title("Titubo"));
                ui.add_space(28.0);
                for (screen, name) in [
                    (Screen::Creatures, "Creatures"),
                    (Screen::Training, "Training"),
                    (Screen::Tracks, "Tracks"),
                    (Screen::Race, "Race"),
                ] {
                    let (fill, color) = if self.screen == screen {
                        (theme::ACCENT_SOFT, theme::ACCENT)
                    } else {
                        (egui::Color32::TRANSPARENT, theme::MUTED)
                    };
                    let text = theme::strong(name).color(color);
                    let tab = egui::Button::new(text)
                        .fill(fill)
                        .stroke(egui::Stroke::NONE)
                        .min_size(egui::vec2(130.0, 46.0));
                    if ui.add(tab).clicked() && self.screen != screen {
                        self.screen = screen;
                        // Training and the other screens change the files these list.
                        match screen {
                            Screen::Creatures => self.creatures.refresh(),
                            Screen::Race => self.racing.refresh(),
                            Screen::Training | Screen::Tracks => {}
                        }
                    }
                }
            });
        });
        match self.screen {
            Screen::Creatures => {
                if self.creatures.ui(ui, &mut self.training) {
                    self.screen = Screen::Training;
                }
            }
            Screen::Training => self.training.ui(ui),
            Screen::Tracks => {
                if let Some(track) = self.tracks.ui(ui, self.training.track()) {
                    self.training.set_track(&track);
                    self.screen = Screen::Training;
                }
            }
            Screen::Race => self.racing.ui(ui),
        }
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([1100.0, 680.0])
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon/icon.png"))
                    .expect("the bundled icon is a valid PNG"),
            ),
        ..Default::default()
    };
    eframe::run_native(
        "Titubo",
        options,
        Box::new(|context| {
            theme::apply(&context.egui_ctx);
            let training = Training::new();
            Ok(Box::new(App {
                screen: Screen::Creatures,
                tracks: Tracks::new(training.track()),
                training,
                creatures: Creatures::new(),
                racing: Racing::new(),
            }))
        }),
    )
}
