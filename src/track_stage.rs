//! The track being edited, drawn whole, with a block under each piece.

use crate::{theme, view};
use eframe::egui::{
    self, Align2, CursorIcon, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
};
use titubo::track::{Kind, Piece, Track};

/// Pixels per meter along the track when zoomed by hand.
const ZOOM: std::ops::RangeInclusive<f32> = 3.0..=200.0;
/// The most pixels a meter of height takes.
const TALLEST: f32 = 160.0;
const BAND: f32 = 60.0;
/// How near the pointer must be to a block's edge or a handle, in pixels.
const REACH: f32 = 12.0;
/// Room past both ends of a fitted track, in pixels.
const MARGIN: f32 = 36.0;

/// What of the track is seen, horizontally.
#[derive(Clone, Copy, Default)]
struct View {
    /// Meters along the track at the left edge.
    left: f32,
    /// Pixels per meter.
    zoom: f32,
}

#[derive(Clone, Copy)]
enum Drag {
    Pan(View),
    Move(usize),
    Length {
        index: usize,
        from: f32,
    },
    /// `per` is how far the handle rises for each meter of height.
    Height {
        index: usize,
        from: f32,
        per: f32,
    },
}

#[derive(Default)]
pub struct Stage {
    pub selected: Option<usize>,
    /// The view panned or zoomed to by hand. Without one the whole track fits.
    view: Option<View>,
    fitted: View,
    /// Pixels per meter of height, and the lowest and highest ground.
    tall: f32,
    low: f32,
    high: f32,
    drag: Option<Drag>,
    /// A new piece being dragged in from the palette, and whether it was let go.
    pub incoming: Option<(Kind, bool)>,
    /// The palette card under the pointer, to show where a click would put it.
    pub offered: bool,
}

/// A piece as the palette and the drop create it.
pub fn new_piece(kind: Kind) -> Piece {
    let (length, height) = match kind {
        Kind::Flat => (5.0, 0.0),
        Kind::Hill => (10.0, 0.5),
        Kind::StepsUp | Kind::StepsDown => (4.0, 0.1),
        Kind::Rubble => (6.0, 0.1),
    };
    Piece::new(kind, length, height)
}

pub fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Flat => "Flat",
        Kind::Hill => "Hill",
        Kind::StepsUp => "Steps up",
        Kind::StepsDown => "Steps down",
        Kind::Rubble => "Rubble",
    }
}

/// Draws the shape of a track as a line filling `area`.
pub fn profile(painter: &egui::Painter, area: Rect, track: &Track, color: egui::Color32) {
    let ground = track.ground();
    let points = &ground.points()[1..ground.points().len() - 1];
    let (mut low, mut high) = (0.0_f32, 0.0_f32);
    for &[_, y] in points {
        low = low.min(y);
        high = high.max(y);
    }
    // Keeps nearly flat shapes from looking like mountains.
    let tall = area.height() / (high - low).max(0.3);
    let bottom = area.center().y + (high - low) * tall / 2.0;
    let line = points
        .iter()
        .map(|&[x, y]| {
            let along = x / ground.finish().max(1e-3);
            pos2(
                area.left() + along * area.width(),
                bottom - (y - low) * tall,
            )
        })
        .collect();
    painter.add(egui::Shape::line(line, Stroke::new(2.0, color)));
}

/// Where each piece starts, and last where the track ends.
fn edges(track: &Track) -> Vec<f32> {
    let mut at = 0.0;
    std::iter::once(0.0)
        .chain(track.pieces.iter().map(|piece| {
            at += piece.length;
            at
        }))
        .collect()
}

impl Stage {
    /// Shows the whole track again.
    pub fn fit(&mut self) {
        self.view = None;
    }

    pub fn is_fitted(&self) -> bool {
        self.view.is_none()
    }

    /// Where a piece added by a click goes.
    pub fn insertion(&self, count: usize) -> usize {
        self.selected.map_or(count, |index| (index + 1).min(count))
    }

    pub fn insert(&mut self, track: &mut Track, at: usize, piece: Piece) {
        track.pieces.insert(at, piece);
        self.selected = Some(at);
    }

    pub fn ui(&mut self, ui: &mut Ui, track: &mut Track) {
        let area = ui.available_rect_before_wrap();
        let background = ui.allocate_rect(area, Sense::click_and_drag());
        let band = Rect::from_min_max(
            pos2(area.left(), area.bottom() - BAND - 10.0),
            pos2(area.right(), area.bottom() - 10.0),
        );
        // The ground goes between the buttons on top and the distance labels above the band.
        let room = Rect::from_min_max(
            pos2(area.left(), area.top() + 70.0),
            pos2(area.right(), band.top() - 44.0),
        );

        // Nothing rescales under a held button, so a drag stays under the pointer.
        if !ui.input(|i| i.pointer.any_down()) || self.tall == 0.0 {
            self.measure(track, area, room);
        }
        self.steer(ui, area, &background);

        let view = self.view.unwrap_or(self.fitted);
        let (low, tall) = (self.low, self.tall);
        let spare = room.height() - (self.high - low) * tall;
        let bottom = room.bottom() - spare.max(0.0) * 0.35;
        let across = move |x: f32| area.left() + (x - view.left) * view.zoom;
        let screen = move |[x, y]: [f32; 2]| pos2(across(x), bottom - (y - low) * tall);
        let pointer = ui.input(|i| i.pointer.interact_pos());
        let along = |at: Pos2| view.left + (at.x - area.left()) / view.zoom;
        let piece_at = |at: Pos2, track: &Track| {
            let x = along(at);
            edges(track)
                .windows(2)
                .position(|span| (span[0]..span[1]).contains(&x))
        };

        if background.clicked()
            && let Some(at) = background.interact_pointer_pos()
        {
            self.selected = piece_at(at, track);
        }

        let painter = ui.painter_at(area);
        painter.rect_filled(area, 0.0, theme::SKY);
        let ground = track.ground();
        view::draw_surface(&painter, area, &ground, &screen);
        // A level ruler, since marks riding the exaggerated hills are hard to read.
        let spacing = view::mark_spacing(view.zoom);
        for mark in 0..=(ground.finish() / spacing) as usize {
            let x = mark as f32 * spacing;
            painter.text(
                pos2(across(x), band.top() - 8.0),
                Align2::CENTER_BOTTOM,
                format!("{x} m"),
                FontId::proportional(14.0),
                theme::INK,
            );
        }
        let starts = edges(track);
        for &x in &starts {
            painter.extend(egui::Shape::dashed_line(
                &[pos2(across(x), room.top()), pos2(across(x), band.top())],
                Stroke::new(1.0, theme::GRID),
                6.0,
                6.0,
            ));
        }
        if let Some(index) = self.selected.filter(|&i| i < track.pieces.len()) {
            let [start, end] = [starts[index], starts[index + 1]];
            let column =
                Rect::from_x_y_ranges(across(start)..=across(end), room.top()..=band.top());
            painter.rect_filled(column, 0.0, theme::GHOST);
            let stretch = ground
                .points()
                .iter()
                .filter(|[x, _]| (start - 1e-3..=end + 1e-3).contains(x))
                .map(|&point| screen(point))
                .collect();
            painter.add(egui::Shape::line(
                stretch,
                Stroke::new(4.0, theme::SELECTED),
            ));
        }

        self.blocks(ui, track, band, &across);
        self.height_handle(ui, track, &screen);
        self.drag_on(ui, track, view);

        // The gap a dragged or offered piece would go into.
        let gap_at = |at: Pos2, track: &Track| {
            let x = along(at);
            edges(track)
                .windows(2)
                .filter(|span| (span[0] + span[1]) / 2.0 < x)
                .count()
        };
        let mut line = None;
        if let Some((kind, released)) = self.incoming.take()
            && let Some(at) = pointer.filter(|&at| area.contains(at))
        {
            let gap = gap_at(at, track);
            if released {
                self.insert(track, gap, new_piece(kind));
            } else {
                line = Some(gap);
            }
        } else if let Some(Drag::Move(from)) = self.drag {
            line = pointer
                .map(|at| gap_at(at, track))
                .filter(|&gap| gap != from && gap != from + 1);
            if ui.input(|i| i.pointer.any_released()) {
                if let Some(gap) = line.take() {
                    let to = if gap > from { gap - 1 } else { gap };
                    let piece = track.pieces.remove(from);
                    track.pieces.insert(to, piece);
                    self.selected = Some(to);
                }
                self.drag = None;
            }
        } else if self.offered {
            line = Some(self.insertion(track.pieces.len()));
        }
        if let Some(gap) = line {
            let x = across(edges(track)[gap]);
            painter.line_segment(
                [pos2(x, room.top()), pos2(x, band.bottom())],
                Stroke::new(4.0, theme::ACCENT),
            );
        }

        if tall > 1.5 * view.zoom {
            painter.text(
                area.left_top() + vec2(20.0, 22.0),
                Align2::LEFT_TOP,
                format!("Heights drawn {:.0}× taller", tall / view.zoom),
                FontId::proportional(14.0),
                theme::MUTED,
            );
        }
        if !ui.input(|i| i.pointer.any_down()) {
            self.drag = None;
        }
    }

    fn measure(&mut self, track: &Track, area: Rect, room: Rect) {
        let ground = track.ground();
        let length = ground.finish().max(1.0);
        let zoom = ((area.width() - 2.0 * MARGIN) / length).min(*ZOOM.end());
        self.fitted = View {
            left: length / 2.0 - area.width() / 2.0 / zoom,
            zoom,
        };
        (self.low, self.high) = ground
            .points()
            .iter()
            .fold((0.0, 0.0), |(low, high), &[_, y]| (y.min(low), y.max(high)));
        self.tall = (room.height() * 0.55 / (self.high - self.low).max(2.0)).min(TALLEST);
    }

    /// Pans on a drag of the empty stage and zooms on scroll.
    fn steer(&mut self, ui: &Ui, area: Rect, background: &egui::Response) {
        let current = self.view.unwrap_or(self.fitted);
        if background.drag_started() {
            self.drag = Some(Drag::Pan(current));
        }
        // The blocks and handles on top of the background zoom too.
        if ui.rect_contains_pointer(area)
            && let Some(pointer) = ui.input(|i| i.pointer.hover_pos())
        {
            let factor = ui.input(|i| (i.smooth_scroll_delta().y * 0.004).exp() * i.zoom_delta());
            if factor != 1.0 {
                let floor = ZOOM.start().min(self.fitted.zoom);
                let zoom = (current.zoom * factor).clamp(floor, *ZOOM.end());
                let offset = pointer.x - area.left();
                self.view = Some(View {
                    left: current.left + offset / current.zoom - offset / zoom,
                    zoom,
                });
            }
        }
    }

    /// One block per piece: click to pick, drag to reorder, drag the right edge to stretch.
    fn blocks(&mut self, ui: &mut Ui, track: &Track, band: Rect, across: &impl Fn(f32) -> f32) {
        let starts = edges(track);
        let painter = ui.painter_at(band.expand(2.0));
        let blocks: Vec<Rect> = starts
            .windows(2)
            .map(|span| {
                Rect::from_x_y_ranges(across(span[0])..=across(span[1]), band.y_range())
                    .shrink2(vec2(1.5, 0.0))
            })
            .collect();

        for (index, (&block, piece)) in blocks.iter().zip(&track.pieces).enumerate() {
            let response = ui
                .interact(
                    block,
                    ui.scope_id().with(("block", index)),
                    Sense::click_and_drag(),
                )
                .on_hover_and_drag_cursor(CursorIcon::Grab)
                .on_hover_text(format!("{}, {:.1} m", kind_name(piece.kind), piece.length));
            if response.clicked() {
                self.selected = Some(index);
            }
            if response.drag_started() {
                self.selected = Some(index);
                self.drag = Some(Drag::Move(index));
            }
            let selected = self.selected == Some(index);
            let (fill, stroke) = if selected {
                (theme::ACCENT_SOFT, Stroke::new(2.0, theme::ACCENT))
            } else if response.hovered() {
                (theme::SURFACE, Stroke::new(1.5, theme::ACCENT))
            } else {
                (theme::SURFACE, Stroke::new(1.0, theme::BORDER))
            };
            painter.rect(block, 8, fill, stroke, StrokeKind::Inside);

            let text = format!("{}\n{:.1} m", kind_name(piece.kind), piece.length);
            let label = painter.layout_no_wrap(text, FontId::proportional(14.0), theme::INK);
            if label.size().x + 10.0 <= block.width() {
                painter.galley(block.center() - label.size() / 2.0, label, theme::INK);
            } else if block.width() >= 14.0 {
                let shape = Track {
                    pieces: vec![*piece],
                };
                let inner = block.shrink2(vec2(4.0, 20.0));
                profile(&painter, inner, &shape, theme::INK);
            }
        }

        for (index, (&block, piece)) in blocks.iter().zip(&track.pieces).enumerate() {
            // Narrow blocks keep most of their width for picking.
            let reach = (block.width() * 0.25).clamp(4.0, REACH);
            let touch = Rect::from_x_y_ranges(
                block.right() - reach..=block.right() + reach.min(6.0),
                band.y_range(),
            );
            let response = ui
                .interact(touch, ui.scope_id().with(("edge", index)), Sense::drag())
                .on_hover_and_drag_cursor(CursorIcon::ResizeHorizontal);
            if response.drag_started() {
                self.selected = Some(index);
                self.drag = Some(Drag::Length {
                    index,
                    from: piece.length,
                });
            }
            if self.selected == Some(index) || response.hovered() {
                let grip = Rect::from_center_size(
                    pos2(block.right(), band.center().y),
                    vec2(8.0, BAND * 0.6),
                );
                painter.rect(
                    grip,
                    4,
                    theme::SELECTED,
                    Stroke::new(1.5, theme::SURFACE),
                    StrokeKind::Outside,
                );
            }
        }
    }

    /// The handle on the terrain that raises or lowers the picked piece.
    fn height_handle(&mut self, ui: &mut Ui, track: &Track, screen: &impl Fn([f32; 2]) -> Pos2) {
        let Some(index) = self.selected else { return };
        let Some(piece) = track.pieces.get(index) else {
            return;
        };
        if piece.kind == Kind::Flat {
            return;
        }
        let ground = track.ground();
        let starts = edges(track);
        let [start, end] = [starts[index], starts[index + 1]];
        let base = ground.height_at(start - 1e-3);
        let middle = (start + end) / 2.0;
        let (x, per) = match piece.kind {
            Kind::StepsUp | Kind::StepsDown => {
                let climbed = ground.height_at(end - 1e-3) - base;
                let steps = (climbed / piece.height).round();
                (end - 1e-3, steps)
            }
            _ => (middle, 1.0),
        };
        let center = screen([x, base + per * piece.height]);
        let touch = Rect::from_center_size(center, Vec2::splat(2.0 * REACH + 4.0));
        let response = ui
            .interact(touch, ui.scope_id().with("height"), Sense::drag())
            .on_hover_and_drag_cursor(CursorIcon::ResizeVertical);
        if response.drag_started() {
            self.drag = Some(Drag::Height {
                index,
                from: piece.height,
                per,
            });
        }
        let held = response.hovered() || response.dragged();
        let painter = ui.painter();
        painter.circle(
            center,
            if held { REACH } else { REACH - 3.0 },
            theme::SURFACE,
            Stroke::new(3.0, theme::SELECTED),
        );
        // A flight going down has its steps above the handle.
        let (offset, align) = if per < 0.0 {
            (REACH + 6.0, Align2::CENTER_TOP)
        } else {
            (-REACH - 6.0, Align2::CENTER_BOTTOM)
        };
        painter.text(
            center + vec2(0.0, offset),
            align,
            format!("{:.2} m", piece.height),
            FontId::proportional(15.0),
            theme::INK,
        );
    }

    /// Applies the drag in progress, always from where it began.
    fn drag_on(&mut self, ui: &Ui, track: &mut Track, view: View) {
        let (Some(drag), Some(from), Some(to)) = (
            self.drag,
            ui.input(|i| i.pointer.press_origin()),
            ui.input(|i| i.pointer.interact_pos()),
        ) else {
            return;
        };
        let moved = to - from;
        match drag {
            Drag::Pan(start) => {
                self.view = Some(View {
                    left: start.left - moved.x / start.zoom,
                    ..start
                });
            }
            Drag::Length { index, from } => {
                let piece = &mut track.pieces[index];
                // Tenths of a meter, as the sliders show.
                piece.length = ((from + moved.x / view.zoom) * 10.0).round() / 10.0;
                *piece = piece.clamped();
            }
            Drag::Height { index, from, per } => {
                let piece = &mut track.pieces[index];
                let risen = -moved.y / self.tall / per;
                piece.height = ((from + risen) * 100.0).round() / 100.0;
                *piece = piece.clamped();
            }
            Drag::Move(_) => ui.ctx().set_cursor_icon(CursorIcon::Grabbing),
        }
    }
}
