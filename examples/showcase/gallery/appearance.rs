use dutchy_egui::{Text, ThemePicker, ThemePreferences, tokens::space};
use egui::Ui;

pub fn show(ui: &mut Ui, app: &mut super::Showcase) {
    ui.add(Text::heading("Theme picker"));
    ui.add_space(space::LG);
    let current =
        ThemePreferences::new(app.accent, app.mode).with_reduced_motion(app.reduced_motion);
    if let Some(next) = ThemePicker::new("gallery-appearance", current)
        .show(ui)
        .requested
    {
        app.accent = next.accent;
        app.mode = next.mode;
        app.reduced_motion = next.reduced_motion;
        next.theme().apply(ui.ctx());
    }
}
