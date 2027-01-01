use eframe::egui::{
    self, Button, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame,
    Margin, Response, RichText, Stroke, TextStyle, Theme, Ui, epaint::text::VariationCoords, vec2,
};
use std::sync::Arc;

pub const BACKGROUND: Color32 = Color32::from_rgb(240, 243, 249);
pub const SURFACE: Color32 = Color32::WHITE;
pub const BORDER: Color32 = Color32::from_rgb(220, 226, 238);
pub const INK: Color32 = Color32::from_rgb(24, 32, 51);
pub const MUTED: Color32 = Color32::from_rgb(85, 96, 122);
pub const ACCENT: Color32 = Color32::from_rgb(59, 91, 219);
const ACCENT_HOVER: Color32 = Color32::from_rgb(47, 76, 196);
const ACCENT_PRESSED: Color32 = Color32::from_rgb(38, 62, 165);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(225, 232, 255);
const FILL: Color32 = Color32::from_rgb(232, 236, 245);
const FILL_HOVER: Color32 = Color32::from_rgb(219, 225, 240);
const TRACK: Color32 = Color32::from_rgb(190, 199, 220);
pub const REFUSED: Color32 = Color32::from_rgb(190, 40, 50);

pub const SKY: Color32 = Color32::from_rgb(232, 241, 255);
pub const GROUND: Color32 = Color32::from_rgb(232, 213, 176);
pub const GROUND_EDGE: Color32 = Color32::from_rgb(150, 121, 78);
pub const LEADER: Color32 = ACCENT;
pub const GHOST: Color32 = Color32::from_rgba_premultiplied(2, 3, 4, 14);
pub const FALLEN: Color32 = Color32::from_rgba_premultiplied(1, 1, 2, 5);

/// One color per place at the start of a race.
pub const RACERS: [Color32; 6] = [
    ACCENT,
    Color32::from_rgb(214, 62, 72),
    Color32::from_rgb(30, 142, 92),
    Color32::from_rgb(224, 124, 18),
    Color32::from_rgb(138, 74, 186),
    Color32::from_rgb(14, 134, 148),
];

pub const GRID: Color32 = Color32::from_black_alpha(16);
pub const JOINT: Color32 = Color32::WHITE;
pub const SELECTED: Color32 = Color32::from_rgb(224, 124, 18);

const BOLD: &str = "bold";
const SEMIBOLD: &str = "semibold";

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(BOLD.into()))
}

pub fn title(text: impl Into<String>) -> RichText {
    RichText::new(text).font(bold(30.0))
}

pub fn muted(text: impl Into<String>) -> RichText {
    RichText::new(text).color(MUTED)
}

pub fn strong(text: &str) -> RichText {
    RichText::new(text).font(FontId::new(17.0, FontFamily::Name(SEMIBOLD.into())))
}

pub fn checkbox(ui: &mut Ui, enabled: bool, value: &mut bool, text: &str) -> Response {
    ui.scope(|ui| {
        let checked = *value;
        let widgets = &mut ui.visuals_mut().widgets;
        for state in [
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.active,
        ] {
            if checked {
                state.bg_fill = ACCENT;
                state.bg_stroke = Stroke::NONE;
                state.fg_stroke = Stroke::new(2.0, Color32::WHITE);
            } else {
                state.bg_fill = SURFACE;
                state.bg_stroke = Stroke::new(1.5, MUTED);
            }
        }
        let label = RichText::new(text).color(INK);
        ui.add_enabled(enabled, egui::Checkbox::new(value, label))
    })
    .inner
}

/// The one action a screen is for.
pub fn primary(ui: &mut Ui, enabled: bool, text: &str) -> Response {
    ui.scope(|ui| {
        let widgets = &mut ui.visuals_mut().widgets;
        for (state, fill) in [
            (&mut widgets.inactive, ACCENT),
            (&mut widgets.hovered, ACCENT_HOVER),
            (&mut widgets.active, ACCENT_PRESSED),
        ] {
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::NONE;
            state.fg_stroke.color = Color32::WHITE;
        }
        ui.add_enabled(
            enabled,
            Button::new(strong(text)).min_size(vec2(120.0, 46.0)),
        )
    })
    .inner
}

pub fn card() -> Frame {
    Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(14)
        .inner_margin(Margin::same(18))
}

/// The side and bottom panels of a screen.
pub fn panel() -> Frame {
    Frame::new().fill(SURFACE).inner_margin(Margin::same(22))
}

pub fn apply(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    ctx.set_theme(Theme::Light);
    ctx.all_styles_mut(|style| {
        let proportional = FontFamily::Proportional;
        let semibold = FontFamily::Name(SEMIBOLD.into());
        style.text_styles = [
            (TextStyle::Small, FontId::new(14.0, proportional.clone())),
            (TextStyle::Body, FontId::new(17.0, proportional)),
            (TextStyle::Button, FontId::new(17.0, semibold)),
            (TextStyle::Heading, bold(24.0)),
            (TextStyle::Monospace, FontId::monospace(16.0)),
        ]
        .into();

        let spacing = &mut style.spacing;
        spacing.item_spacing = vec2(10.0, 12.0);
        spacing.button_padding = vec2(16.0, 9.0);
        spacing.interact_size = vec2(44.0, 44.0);
        spacing.icon_width = 22.0;
        spacing.icon_width_inner = 12.0;
        spacing.slider_width = 160.0;
        spacing.menu_margin = Margin::same(14);
        style.interaction.selectable_labels = false;

        let visuals = &mut style.visuals;
        visuals.panel_fill = BACKGROUND;
        visuals.window_fill = SURFACE;
        visuals.window_stroke = Stroke::new(1.0, BORDER);
        visuals.extreme_bg_color = BACKGROUND;
        visuals.weak_text_color = Some(MUTED);
        visuals.selection.bg_fill = ACCENT_SOFT;
        visuals.selection.stroke = Stroke::new(1.5, ACCENT_PRESSED);
        visuals.text_cursor.stroke.color = ACCENT;
        visuals.slider_trailing_fill = true;

        let widgets = &mut visuals.widgets;
        widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
        widgets.noninteractive.fg_stroke.color = INK;
        for (state, fill) in [
            (&mut widgets.inactive, FILL),
            (&mut widgets.hovered, FILL_HOVER),
            (&mut widgets.active, ACCENT_SOFT),
            (&mut widgets.open, FILL_HOVER),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::NONE;
            state.fg_stroke.color = INK;
            state.corner_radius = CornerRadius::same(10);
            state.expansion = 0.0;
        }
        widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
        widgets.inactive.bg_fill = TRACK;
        widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    });
}

fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let fallbacks = fonts.families[&FontFamily::Proportional].clone();
    for (name, weight, family) in [
        ("inter", 400.0, FontFamily::Proportional),
        (SEMIBOLD, 600.0, FontFamily::Name(SEMIBOLD.into())),
        (BOLD, 700.0, FontFamily::Name(BOLD.into())),
    ] {
        let mut font = FontData::from_static(include_bytes!("../assets/Inter.ttf"));
        font.tweak.coords = VariationCoords::new([("wght", weight)]);
        fonts.font_data.insert(name.to_owned(), Arc::new(font));
        let mut chain = vec![name.to_owned()];
        chain.extend(fallbacks.iter().cloned());
        fonts.families.insert(family, chain);
    }
    fonts
}
