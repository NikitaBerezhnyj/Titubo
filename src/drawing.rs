//! The Build screen.

use crate::{theme, view};
use eframe::egui::{self, Key, PointerButton, Pos2, Rect, Stroke, Ui, vec2};
use titubo::creature::{BONE_LENGTH, BONE_RADIUS, Creature, Invalid, MAX_BONES};
use titubo::editor::Editor;

/// Pixels per meter.
const ZOOM: std::ops::RangeInclusive<f32> = 40.0..=400.0;
/// How near the pointer must be to a joint or a bone, in pixels.
const REACH: f32 = 14.0;

pub enum Leave {
    Back,
    Train(Creature),
}

/// A bone being drawn.
struct Draft {
    parent: Option<usize>,
    /// From the joint on, in meters from the head.
    points: Vec<[f32; 2]>,
}

pub struct Drawing {
    editor: Editor,
    draft: Option<Draft>,
    selected: Option<usize>,
    /// Why the last drawn bone was not added.
    refused: Option<Invalid>,
    /// Pixels per meter.
    zoom: f32,
    /// The point in the middle of the view, in meters.
    center: [f32; 2],
    /// Draws bones as straight lines, as holding Shift does.
    straight: bool,
}

impl Default for Drawing {
    fn default() -> Self {
        Self {
            editor: Editor::default(),
            draft: None,
            selected: None,
            refused: None,
            zoom: 150.0,
            center: [0.0, -0.5],
            straight: false,
        }
    }
}

impl Drawing {
    /// Returns how the user left the screen, if they did.
    pub fn ui(&mut self, ui: &mut Ui) -> Option<Leave> {
        if self.draft.is_none() {
            let (delete, undo) = ui.input_mut(|i| {
                (
                    i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace),
                    i.consume_key(egui::Modifiers::COMMAND, Key::Z),
                )
            });
            if delete {
                self.delete();
            }
            if undo {
                self.undo();
            }
        }
        let leave = egui::Panel::right("drawing")
            .exact_size(360.0)
            .resizable(false)
            .frame(theme::panel())
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| self.controls(ui))
                    .inner
            })
            .inner;
        egui::CentralPanel::default()
            .frame(egui::Frame::new())
            .show(ui, |ui| self.canvas(ui));
        leave
    }

    fn controls(&mut self, ui: &mut Ui) -> Option<Leave> {
        let back = ui.button("Back to creatures").clicked();
        ui.heading("Draw a creature");
        ui.label("Drag from the head or a joint to add a bone. Click a bone to select it.");
        ui.label("Draw it facing right: that is the way it will walk.");
        ui.label(format!(
            "A bone is {} to {} m from end to end. The grid squares are 1 m.",
            BONE_LENGTH.start(),
            BONE_LENGTH.end()
        ));
        ui.weak("Scroll to zoom, drag with the right button to pan.");

        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.straight, false, "Freehand");
            ui.selectable_value(&mut self.straight, true, "Straight line")
                .on_hover_text("Or hold Shift while drawing");
        });

        ui.separator();
        let bones = self.editor.creature().skeleton.bones.len();
        ui.label(format!("{bones} of {MAX_BONES} bones"));
        ui.horizontal(|ui| {
            let undo = egui::Button::new("Undo");
            if ui
                .add_enabled(self.editor.can_undo(), undo)
                .on_hover_text("Ctrl+Z")
                .clicked()
            {
                self.undo();
            }
            let delete = egui::Button::new("Delete bone");
            if ui
                .add_enabled(self.selected.is_some(), delete)
                .on_hover_text("Delete: removes the selected bone and all that hangs from it")
                .clicked()
            {
                self.delete();
            }
            if ui
                .add_enabled(bones > 0, egui::Button::new("Clear"))
                .clicked()
            {
                self.editor.clear();
                self.forget_marks();
            }
        });
        if let Some(reason) = self.refused {
            ui.colored_label(theme::REFUSED, format!("Not added. {reason}"));
        }

        ui.separator();
        let creature = self.editor.creature();
        let valid = creature.skeleton.validate();
        let send = theme::primary(ui, valid.is_ok(), "Train this creature").clicked();
        if let Err(reason) = valid {
            ui.colored_label(theme::REFUSED, reason.to_string());
        }
        if send {
            Some(Leave::Train(self.editor.creature().clone()))
        } else {
            back.then_some(Leave::Back)
        }
    }

    fn canvas(&mut self, ui: &mut Ui) {
        let area = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(area, egui::Sense::click_and_drag());

        if response.dragged_by(PointerButton::Secondary) {
            let moved = response.drag_delta() / self.zoom;
            self.center = [self.center[0] - moved.x, self.center[1] + moved.y];
        }
        if response.hovered() {
            let factor = ui.input(|i| (i.smooth_scroll_delta().y * 0.004).exp() * i.zoom_delta());
            self.zoom = (self.zoom * factor).clamp(*ZOOM.start(), *ZOOM.end());
        }

        let (zoom, center) = (self.zoom, self.center);
        let screen = |[x, y]: [f32; 2]| area.center() + vec2(x - center[0], center[1] - y) * zoom;
        let meters = |at: Pos2| {
            let offset = (at - area.center()) / zoom;
            [center[0] + offset.x, center[1] - offset.y]
        };
        let reach = REACH / zoom;

        if response.drag_started_by(PointerButton::Primary)
            && let Some(origin) = ui.input(|i| i.pointer.press_origin())
            && let Some(parent) = self.editor.joint_near(meters(origin), reach)
        {
            let joint = parent.map_or([0.0, 0.0], |bone| {
                self.editor.creature().skeleton.bones[bone].end
            });
            self.draft = Some(Draft {
                parent,
                points: vec![joint],
            });
            self.refused = None;
        }
        if let Some(at) = response.interact_pointer_pos()
            && let Some(draft) = &mut self.draft
        {
            if self.straight || ui.input(|i| i.modifiers.shift) {
                draft.points.truncate(1);
            }
            draft.points.push(meters(at));
        }
        if response.drag_stopped_by(PointerButton::Primary) {
            if let Some(draft) = self.draft.take() {
                self.refused = self.editor.add(draft.parent, &draft.points).err();
                self.selected = None;
            }
        } else if !response.dragged_by(PointerButton::Primary) {
            self.draft = None;
        }
        if response.clicked()
            && let Some(at) = response.interact_pointer_pos()
        {
            self.selected = self.editor.bone_near(meters(at), reach.max(BONE_RADIUS));
        }

        let painter = ui.painter_at(area);
        painter.rect_filled(area, 0.0, theme::SKY);
        grid(&painter, area, meters(area.left_top()), zoom, &screen);

        let creature = self.editor.creature();
        view::head(&painter, screen([0.0, 0.0]), theme::LEADER, zoom);
        for (index, stroke) in creature.strokes.iter().enumerate() {
            let [x, y] = creature.skeleton.start(index);
            let points = stroke.iter().map(|p| screen([p[0] + x, p[1] + y]));
            let color = if self.selected == Some(index) {
                theme::SELECTED
            } else {
                theme::LEADER
            };
            view::bone(&painter, points.collect(), color, zoom);
        }
        let ends = creature.skeleton.bones.iter().map(|bone| bone.end);
        for joint in std::iter::once([0.0, 0.0]).chain(ends) {
            painter.circle_filled(screen(joint), BONE_RADIUS * zoom * 0.6, theme::JOINT);
        }

        if let Some(draft) = &self.draft {
            let [joint, end] = [draft.points[0], draft.points[draft.points.len() - 1]];
            let length = (end[0] - joint[0]).hypot(end[1] - joint[1]);
            let color = if BONE_LENGTH.contains(&length) {
                theme::INK
            } else {
                theme::REFUSED
            };
            let points = draft.points.iter().map(|&p| screen(p)).collect();
            view::bone(&painter, points, theme::GHOST, zoom);
            painter.line_segment([screen(joint), screen(end)], Stroke::new(1.5, color));
            painter.text(
                screen(end) + vec2(14.0, -14.0),
                egui::Align2::LEFT_BOTTOM,
                format!("{length:.2} m"),
                egui::FontId::proportional(15.0),
                color,
            );
        } else if let Some(at) = response.hover_pos()
            && let Some(parent) = self.editor.joint_near(meters(at), reach)
        {
            let joint = parent.map_or([0.0, 0.0], |bone| creature.skeleton.bones[bone].end);
            painter.circle_stroke(screen(joint), REACH, Stroke::new(2.0, theme::SELECTED));
        }
    }

    fn delete(&mut self) {
        if let Some(bone) = self.selected {
            self.editor.delete(bone);
            self.forget_marks();
        }
    }

    fn undo(&mut self) {
        self.editor.undo();
        self.forget_marks();
    }

    /// Bone numbers and refusals mean nothing after the creature changed.
    fn forget_marks(&mut self) {
        self.selected = None;
        self.refused = None;
    }
}

/// Lines every meter from the head.
fn grid(
    painter: &egui::Painter,
    area: Rect,
    top_left: [f32; 2],
    zoom: f32,
    screen: &impl Fn([f32; 2]) -> Pos2,
) {
    let stroke = Stroke::new(1.0, theme::GRID);
    let first = screen([top_left[0].ceil(), top_left[1].floor()]);
    for column in 0..=(area.width() / zoom) as usize {
        painter.vline(first.x + column as f32 * zoom, area.y_range(), stroke);
    }
    for row in 0..=(area.height() / zoom) as usize {
        painter.hline(area.x_range(), first.y + row as f32 * zoom, stroke);
    }
}
