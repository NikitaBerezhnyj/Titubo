use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, Theme, epaint::text::VariationCoords,
};
use std::sync::Arc;

pub const SKY: Color32 = Color32::from_rgb(238, 244, 250);
pub const GROUND: Color32 = Color32::from_rgb(214, 206, 190);
pub const GROUND_EDGE: Color32 = Color32::from_rgb(122, 110, 90);
pub const INK: Color32 = Color32::from_rgb(45, 45, 50);
pub const LEADER: Color32 = Color32::from_rgb(34, 92, 196);
pub const GHOST: Color32 = Color32::from_black_alpha(22);
pub const FALLEN: Color32 = Color32::from_black_alpha(8);

/// One color per place at the start of a race.
pub const RACERS: [Color32; 6] = [
    LEADER,
    Color32::from_rgb(200, 60, 50),
    Color32::from_rgb(40, 140, 80),
    Color32::from_rgb(214, 120, 20),
    Color32::from_rgb(130, 70, 170),
    Color32::from_rgb(20, 130, 140),
];

pub const GRID: Color32 = Color32::from_black_alpha(14);
pub const JOINT: Color32 = Color32::WHITE;
pub const SELECTED: Color32 = Color32::from_rgb(214, 120, 20);
pub const REFUSED: Color32 = Color32::from_rgb(180, 40, 40);

pub fn apply(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let mut rubik = FontData::from_static(include_bytes!("../assets/Rubik.ttf"));
    rubik.tweak.coords = VariationCoords::new([("wght", 400.0)]);
    fonts.font_data.insert("rubik".to_owned(), Arc::new(rubik));
    let family = fonts.families.entry(FontFamily::Proportional).or_default();
    family.insert(0, "rubik".to_owned());
    ctx.set_fonts(fonts);
    ctx.set_theme(Theme::Light);
}
