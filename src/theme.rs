use eframe::egui::{
    self, FontData, FontDefinitions, FontFamily, Theme, epaint::text::VariationCoords,
};
use std::sync::Arc;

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
