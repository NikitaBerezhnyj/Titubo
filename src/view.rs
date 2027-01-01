use crate::theme;
use eframe::egui::{self, Color32, Pos2, Rect, Shape, Stroke, pos2, vec2};
use titubo::creature::{BONE_RADIUS, Creature, HEAD_RADIUS};
use titubo::physics::Simulation;
use titubo::race::Race;
use titubo::track::Ground;
use titubo::trainer::Trainer;

/// Pixels per meter.
const ZOOM: std::ops::RangeInclusive<f32> = 6.0..=400.0;
/// How far the ground is drawn past the ends of the track, in meters.
const BEYOND: f32 = 1000.0;
/// How high above the ground the following camera looks, in meters.
const EYE_HEIGHT: f32 = 1.8;

pub struct Camera {
    pub follow: bool,
    /// Pixels per meter.
    zoom: f32,
    /// The point in the middle of the view, in meters.
    center: Pos2,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            follow: true,
            zoom: 120.0,
            center: pos2(0.0, EYE_HEIGHT),
        }
    }
}

impl Camera {
    /// A free camera over the start of a track, far enough to show several pieces.
    pub fn overview() -> Self {
        Self {
            follow: false,
            zoom: 32.0,
            center: pos2(15.0, EYE_HEIGHT),
        }
    }

    pub fn look_at(&mut self, x: f32, ground_height: f32) {
        self.center = pos2(x, ground_height + EYE_HEIGHT);
    }

    /// Glides toward the leader unless the view was panned away.
    fn chase(&mut self, ui: &egui::Ui, ground: &Ground, leader: &Simulation, hurry: f32) {
        if !self.follow {
            return;
        }
        let [x, _] = leader.head();
        let target = pos2(x, ground.height_at(x) + EYE_HEIGHT);
        let seconds = ui.input(|i| i.stable_dt);
        let closed = 1.0 - (-6.0 * hurry * seconds).exp();
        self.center += (target - self.center) * closed;
        // While paused nothing else asks for the frames the camera needs to arrive.
        if (target - self.center).length() * self.zoom > 0.5 {
            ui.ctx().request_repaint();
        }
    }

    /// Pans on drag and zooms on scroll.
    fn steer(&mut self, ui: &egui::Ui, response: &egui::Response, area: Rect) {
        if response.dragged() {
            self.follow = false;
            let moved = response.drag_delta() / self.zoom;
            self.center += vec2(-moved.x, moved.y);
        }
        if let Some(pointer) = response.hover_pos() {
            let factor = ui.input(|i| (i.smooth_scroll_delta().y * 0.004).exp() * i.zoom_delta());
            let zoom = (self.zoom * factor).clamp(*ZOOM.start(), *ZOOM.end());
            if !self.follow {
                // Keeps what is under the pointer where it is.
                let offset = pointer - area.center();
                let shift = offset / self.zoom - offset / zoom;
                self.center += vec2(shift.x, -shift.y);
            }
            self.zoom = zoom;
        }
    }

    /// Pixels per meter.
    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    pub fn screen(&self, area: Rect) -> impl Fn([f32; 2]) -> Pos2 + use<> {
        let Camera { zoom, center, .. } = *self;
        move |[x, y]| area.center() + vec2(x - center.x, center.y - y) * zoom
    }
}

/// Draws a creature standing still, as large as fits in `area`.
pub fn portrait(painter: &egui::Painter, area: Rect, drawn: &Creature) {
    let strokes: Vec<Vec<Pos2>> = drawn
        .strokes
        .iter()
        .enumerate()
        .map(|(index, stroke)| {
            let [x, y] = drawn.skeleton.start(index);
            stroke.iter().map(|p| pos2(p[0] + x, p[1] + y)).collect()
        })
        .collect();
    let mut bounds = Rect::from_center_size(Pos2::ZERO, egui::Vec2::splat(2.0 * HEAD_RADIUS));
    for &point in strokes.iter().flatten() {
        bounds.extend_with(point);
    }
    let room = area.size() - egui::Vec2::splat(32.0);
    let zoom = (room.x / bounds.width()).min(room.y / bounds.height());
    let screen = |p: Pos2| {
        let offset = p - bounds.center();
        area.center() + vec2(offset.x, -offset.y) * zoom
    };
    for stroke in strokes {
        let points = stroke.into_iter().map(screen).collect();
        bone(painter, points, theme::INK, zoom);
    }
    head(painter, screen(Pos2::ZERO), theme::INK, zoom);
}

/// Draws a track on its own, with the stretch between `marked` pointed out.
pub fn preview(
    ui: &mut egui::Ui,
    ground: &Ground,
    marked: Option<[f32; 2]>,
    camera: &mut Camera,
) -> egui::Response {
    let area = ui.available_rect_before_wrap();
    let response = ui.allocate_rect(area, egui::Sense::click_and_drag());
    camera.steer(ui, &response, area);

    let screen = camera.screen(area);
    let painter = ui.painter_at(area);
    painter.rect_filled(area, 0.0, theme::SKY);
    draw_ground(&painter, area, ground, camera.zoom, &screen);
    if let Some([start, end]) = marked {
        let stretch = ground
            .points()
            .iter()
            .filter(|[x, _]| (start - 1e-3..=end + 1e-3).contains(x))
            .map(|&point| screen(point))
            .collect();
        painter.add(Shape::line(stretch, Stroke::new(4.0, theme::SELECTED)));
    }
    response
}

/// Draws the track with the running generation, the leader solid and the rest as ghosts.
/// `hurry` is how much faster than real time the creatures move.
pub fn training(
    ui: &mut egui::Ui,
    trainer: &Trainer,
    drawn: &Creature,
    camera: &mut Camera,
    hurry: f32,
) {
    let area = ui.available_rect_before_wrap();
    let response = ui.allocate_rect(area, egui::Sense::click_and_drag());
    let leader = &trainer.attempts()[trainer.leader()];
    let ground = trainer.ground();

    camera.steer(ui, &response, area);
    camera.chase(ui, ground, leader.simulation(), hurry);

    let zoom = camera.zoom;
    let screen = camera.screen(area);
    let painter = ui.painter_at(area);
    painter.rect_filled(area, 0.0, theme::SKY);
    draw_ground(&painter, area, ground, zoom, &screen);

    for attempt in trainer.attempts() {
        let color = if attempt.is_over() {
            theme::FALLEN
        } else {
            theme::GHOST
        };
        creature(&painter, attempt.simulation(), drawn, color, zoom, &screen);
    }
    let leader = leader.simulation();
    creature(&painter, leader, drawn, theme::LEADER, zoom, &screen);
}

/// Draws the racers, each in its color, with the better placed in front.
pub fn race(ui: &mut egui::Ui, race: &Race, camera: &mut Camera) {
    let area = ui.available_rect_before_wrap();
    let response = ui.allocate_rect(area, egui::Sense::click_and_drag());
    let ground = race.ground();

    camera.steer(ui, &response, area);
    let leader = &race.racers()[race.leader()];
    camera.chase(ui, ground, leader.simulation(), 1.0);

    let zoom = camera.zoom;
    let screen = camera.screen(area);
    let painter = ui.painter_at(area);
    painter.rect_filled(area, 0.0, theme::SKY);
    draw_ground(&painter, area, ground, zoom, &screen);

    let finish = ground.finish();
    let foot = screen([finish, ground.height_at(finish)]);
    let top = foot - vec2(0.0, 2.0 * EYE_HEIGHT * zoom);
    painter.line_segment([foot, top], Stroke::new(3.0, theme::INK));
    painter.text(
        top,
        egui::Align2::CENTER_BOTTOM,
        "Finish",
        egui::FontId::proportional(18.0),
        theme::INK,
    );

    for index in race.ranking().into_iter().rev() {
        let racer = &race.racers()[index];
        let color = theme::RACERS[index];
        let drawn = racer.creature();
        creature(&painter, racer.simulation(), drawn, color, zoom, &screen);
    }
}

fn draw_ground(
    painter: &egui::Painter,
    area: Rect,
    ground: &Ground,
    zoom: f32,
    screen: &impl Fn([f32; 2]) -> Pos2,
) {
    let mut points = ground.points().to_vec();
    points[0][0] -= BEYOND;
    points.last_mut().expect("ground has points")[0] += BEYOND;

    // A mesh, because the outline is concave and separate polygons would show seams.
    let mut mesh = egui::Mesh::default();
    let mut outline: Vec<Pos2> = Vec::new();
    for pair in points.windows(2) {
        let (a, b) = (screen(pair[0]), screen(pair[1]));
        if b.x < area.left() || a.x > area.right() {
            continue;
        }
        if outline.is_empty() {
            outline.push(a);
        }
        outline.push(b);
        let first = mesh.vertices.len() as u32;
        let floor = area.bottom().max(a.y).max(b.y);
        for corner in [a, b, pos2(b.x, floor), pos2(a.x, floor)] {
            mesh.colored_vertex(corner, theme::GROUND);
        }
        mesh.add_triangle(first, first + 1, first + 2);
        mesh.add_triangle(first, first + 2, first + 3);
    }
    painter.add(mesh);
    painter.add(Shape::line(outline, Stroke::new(2.0, theme::GROUND_EDGE)));

    // Distance marks show movement while the camera follows over flat ground.
    let spacing = [1.0, 2.0, 5.0, 10.0, 20.0]
        .into_iter()
        .find(|meters| meters * zoom >= 70.0)
        .unwrap_or(50.0);
    let left = screen([0.0, 0.0]).x;
    let first = ((area.left() - left) / (spacing * zoom)).floor().max(0.0) as usize;
    let last = ((area.right() - left) / (spacing * zoom)).ceil().max(0.0) as usize;
    for mark in first..=last {
        let x = mark as f32 * spacing;
        let top = screen([x, ground.height_at(x)]);
        painter.line_segment(
            [top, top + vec2(0.0, 10.0)],
            Stroke::new(2.0, theme::GROUND_EDGE),
        );
        painter.text(
            top + vec2(0.0, 14.0),
            egui::Align2::CENTER_TOP,
            format!("{x} m"),
            egui::FontId::proportional(15.0),
            theme::INK,
        );
    }
}

fn creature(
    painter: &egui::Painter,
    simulation: &Simulation,
    drawn: &Creature,
    color: Color32,
    zoom: f32,
    screen: &impl Fn([f32; 2]) -> Pos2,
) {
    // A broken simulation has no meaningful positions.
    if simulation.exploded() {
        return;
    }
    for (index, stroke) in drawn.strokes.iter().enumerate() {
        let points = simulation.place(index, stroke).map(screen).collect();
        bone(painter, points, color, zoom);
    }
    head(painter, screen(simulation.head()), color, zoom);
}

/// Draws a bone along its stroke, given in screen coordinates.
pub fn bone(painter: &egui::Painter, points: Vec<Pos2>, color: Color32, zoom: f32) {
    let width = 2.0 * BONE_RADIUS * zoom;
    for &end in points.first().into_iter().chain(points.last()) {
        painter.circle_filled(end, width / 2.0, color);
    }
    painter.add(Shape::line(points, Stroke::new(width, color)));
}

pub fn head(painter: &egui::Painter, center: Pos2, color: Color32, zoom: f32) {
    painter.circle_filled(center, HEAD_RADIUS * zoom, color);
}
