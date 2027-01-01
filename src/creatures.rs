//! The Creatures screen: what can be trained, and drawing a new one.

use crate::drawing::{Drawing, Leave};
use crate::training::Training;
use crate::{theme, view};
use eframe::egui::{self, Ui, vec2};
use titubo::creature::{Creature, Skeleton};
use titubo::saving::{Saved, Store};

const CARD_WIDTH: f32 = 294.0;
const CARD_GAP: f32 = 16.0;
const PORTRAIT_HEIGHT: f32 = 160.0;

pub struct Creatures {
    store: Store,
    saved: Vec<(u32, Saved)>,
    /// The saved creature being renamed, and its new name so far.
    renaming: Option<(u32, String)>,
    drawing: Drawing,
    draws: bool,
}

enum Choice {
    Preset(Creature, &'static str),
    Saved(u32),
    Rename,
    Delete(u32),
}

impl Creatures {
    pub fn new() -> Self {
        let mut creatures = Self {
            store: Store::new("save"),
            saved: Vec::new(),
            renaming: None,
            drawing: Drawing::default(),
            draws: false,
        };
        creatures.refresh();
        creatures
    }

    /// Reads the files again. Training reports the ones it cannot read.
    pub fn refresh(&mut self) {
        let (listed, _) = self.store.list();
        self.saved = listed
            .into_iter()
            .filter_map(|(id, _)| Some((id, self.store.load(id).ok()?)))
            .collect();
    }

    /// Returns true when a creature was sent to training.
    pub fn ui(&mut self, ui: &mut Ui, training: &mut Training) -> bool {
        if self.draws {
            let Some(leave) = self.drawing.ui(ui) else {
                return false;
            };
            self.draws = false;
            return match leave {
                Leave::Back => false,
                Leave::Train(creature) => {
                    training.train(creature);
                    self.drawing = Drawing::default();
                    self.refresh();
                    true
                }
            };
        }
        let choice = egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::BACKGROUND).inner_margin(28))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| self.gallery(ui, training))
                    .inner
            })
            .inner;
        match choice {
            Some(Choice::Preset(creature, name)) => {
                training.train_preset(creature, name);
                return true;
            }
            Some(Choice::Saved(id)) => return training.open(id),
            Some(Choice::Rename) => {
                if let Some((id, name)) = self.renaming.take() {
                    training.rename(id, &name);
                    self.refresh();
                }
            }
            Some(Choice::Delete(id)) => {
                training.delete(id);
                self.refresh();
            }
            None => {}
        }
        false
    }

    fn gallery(&mut self, ui: &mut Ui, training: &Training) -> Option<Choice> {
        let mut choice = None;
        ui.horizontal(|ui| {
            ui.label(theme::title("Your creatures"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if theme::primary(ui, true, "Draw a new creature").clicked() {
                    self.draws = true;
                }
            });
        });
        for problem in training.problems() {
            ui.colored_label(theme::REFUSED, problem);
        }
        ui.add_space(8.0);

        let columns = ((ui.available_width() + CARD_GAP) / (CARD_WIDTH + 38.0 + CARD_GAP)) as usize;
        let columns = columns.max(1);
        ui.spacing_mut().item_spacing.x = CARD_GAP;
        if self.saved.is_empty() {
            ui.label(theme::muted(
                "Nothing saved yet. A creature is kept after its first generation.",
            ));
        }
        let renaming = &mut self.renaming;
        for row in self.saved.chunks(columns) {
            ui.horizontal_top(|ui| {
                for (id, saved) in row {
                    let current = training.current() == Some(*id);
                    ui.push_id(id, |ui| {
                        card(ui, &saved.creature, current, |ui| {
                            choice =
                                saved_controls(ui, *id, saved, current, renaming).or(choice.take());
                        });
                    });
                }
            });
            ui.add_space(CARD_GAP - ui.spacing().item_spacing.y);
        }

        ui.add_space(20.0);
        ui.heading("Start from a preset");
        let presets: Vec<_> = Skeleton::presets().into_iter().collect();
        for row in presets.chunks(columns) {
            ui.horizontal_top(|ui| {
                for (name, skeleton) in row {
                    let creature = Creature::straight(skeleton.clone());
                    card(ui, &creature, false, |ui| {
                        ui.label(egui::RichText::new(*name).font(theme::bold(20.0)));
                        ui.horizontal(|ui| {
                            if theme::primary(ui, true, "Train").clicked() {
                                choice = Some(Choice::Preset(creature.clone(), name));
                            }
                        });
                    });
                }
            });
            ui.add_space(CARD_GAP - ui.spacing().item_spacing.y);
        }
        choice
    }
}

/// A creature's portrait with what can be done with it underneath.
fn card(ui: &mut Ui, creature: &Creature, current: bool, below: impl FnOnce(&mut Ui)) {
    let mut frame = theme::card();
    if current {
        frame.stroke = egui::Stroke::new(2.0, theme::ACCENT);
        frame.inner_margin = egui::Margin::same(17);
    }
    frame.show(ui, |ui| {
        ui.vertical(|ui| {
            ui.set_width(CARD_WIDTH);
            let size = vec2(CARD_WIDTH, PORTRAIT_HEIGHT);
            let (area, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            ui.painter().rect_filled(area, 10, theme::SKY);
            view::portrait(&ui.painter_at(area), area, creature);
            below(ui);
        });
    });
}

fn saved_controls(
    ui: &mut Ui,
    id: u32,
    saved: &Saved,
    current: bool,
    renaming: &mut Option<(u32, String)>,
) -> Option<Choice> {
    let mut choice = None;
    if let Some((_, name)) = renaming.as_mut().filter(|r| r.0 == id) {
        let field = egui::TextEdit::singleline(name).desired_width(f32::INFINITY);
        let entered = ui.add(field).lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let named = !name.trim().is_empty();
        let mut cancel = false;
        ui.horizontal(|ui| {
            let ok = theme::primary(ui, named, "Save name").clicked();
            if named && (ok || entered) {
                choice = Some(Choice::Rename);
            }
            cancel = ui.button("Cancel").clicked();
        });
        if cancel {
            *renaming = None;
        }
        return choice;
    }

    let name = egui::RichText::new(&saved.name).font(theme::bold(20.0));
    ui.add(egui::Label::new(name).truncate());
    let mut facts = format!("Generation {}", saved.generations);
    if let Some(best) = saved.history.iter().copied().reduce(f32::max) {
        facts.push_str(&format!(" · best {best:.1} m"));
    }
    if current {
        facts.push_str(" · open");
    }
    ui.label(theme::muted(facts));
    ui.horizontal(|ui| {
        if theme::primary(ui, true, "Train").clicked() {
            choice = Some(Choice::Saved(id));
        }
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.spacing_mut().button_padding.x = 10.0;
        if ui.button("Rename").clicked() {
            *renaming = Some((id, saved.name.clone()));
        }
        ui.menu_button("Delete", |ui| {
            ui.label(format!("{} and what it learned will be gone.", saved.name));
            if ui.button("Yes, delete").clicked() {
                choice = Some(Choice::Delete(id));
            }
        });
    });
    choice
}
