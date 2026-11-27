use crate::{
    Accent, ControlSize, Mode, OptionTile, OptionTileGroup, Segmented, SelectOption, Switch, Text,
    Theme, tokens::space,
};
use egui::{Align, IdSalt, Layout, Response, Ui, UiBuilder, WidgetInfo, accesskit::Role};
use std::borrow::Cow;

/// Application-owned appearance settings for the standard Dutchy palettes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ThemePreferences {
    /// Brand accent.
    pub accent: Accent,
    /// Light or dark palette.
    pub mode: Mode,
    /// Reduce animation in Dutchy components.
    pub reduced_motion: bool,
}

impl ThemePreferences {
    /// Choose an accent and mode, with standard motion.
    pub const fn new(accent: Accent, mode: Mode) -> Self {
        Self {
            accent,
            mode,
            reduced_motion: false,
        }
    }

    /// Choose the reduced-motion preference.
    pub const fn with_reduced_motion(mut self, reduced_motion: bool) -> Self {
        self.reduced_motion = reduced_motion;
        self
    }

    /// Build the theme for the application to apply.
    pub const fn theme(self) -> Theme {
        Theme::new(self.accent, self.mode).with_reduced_motion(self.reduced_motion)
    }
}

/// The appearance group and a proposed settings change.
#[non_exhaustive]
pub struct ThemePickerResponse {
    /// The named appearance group. Changed marks a new request.
    pub response: Response,
    /// The proposed preferences, which the application may apply.
    pub requested: Option<ThemePreferences>,
}

/// Select an accent, a light or dark palette, and reduced motion.
#[must_use = "Call show to render the theme picker"]
pub struct ThemePicker<'a> {
    id: IdSalt,
    preferences: ThemePreferences,
    name: Cow<'a, str>,
    enabled: bool,
}

impl<'a> ThemePicker<'a> {
    /// Bind a stable ID and the current host-owned preferences.
    pub fn new(id: impl egui::AsIdSalt, preferences: ThemePreferences) -> Self {
        Self {
            id: IdSalt::new(id),
            preferences,
            name: Cow::Borrowed("Appearance"),
            enabled: true,
        }
    }

    /// Name the settings group for assistive technology.
    pub fn accessible_name(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.name = name.into();
        self
    }

    /// Keep the settings visible while disabling input.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Show the settings and report a change without applying it to the context.
    pub fn show(self, ui: &mut Ui) -> ThemePickerResponse {
        let id = ui.make_persistent_id(("theme-picker", self.id));
        let interactive = self.enabled
            && !ui.is_sizing_pass()
            && ui.memory(|m| m.allows_interaction(ui.layer_id()));
        let builder = UiBuilder::new()
            .scope_id(id)
            .layout(Layout::top_down(Align::Min))
            .accessibility_role(Role::Group);
        let builder = if interactive {
            builder
        } else {
            builder.disabled()
        };
        let group = ui.scope_builder(builder, |ui| choices(ui, self.preferences));
        let mut response = group.response;
        response.widget_info(|| {
            WidgetInfo::labeled(Role::Group, response.enabled(), self.name.as_ref())
        });
        let requested = (group.inner != self.preferences).then_some(group.inner);
        if requested.is_some() {
            response.mark_changed();
        }
        ThemePickerResponse {
            response,
            requested,
        }
    }
}

fn choices(ui: &mut Ui, mut preferences: ThemePreferences) -> ThemePreferences {
    let accents: Vec<_> = Accent::ALL
        .iter()
        .map(|&accent| OptionTile::new(accent, accent.name()).swatch(accent.color()))
        .collect();
    let mut accent = Some(preferences.accent);
    ui.add(Text::label("Accent"));
    ui.add(OptionTileGroup::new("accent", &mut accent, &accents).accessible_name("Accent"));
    preferences.accent = accent.unwrap_or(preferences.accent);

    let modes = [
        SelectOption::new(Mode::Light, "Light"),
        SelectOption::new(Mode::Dark, "Dark"),
    ];
    let mut mode = Some(preferences.mode);
    ui.add_space(space::SM);
    ui.add(Text::label("Mode"));
    ui.add(
        Segmented::new("mode", &mut mode, &modes)
            .size(ControlSize::Small)
            .accessible_name("Mode"),
    );
    preferences.mode = mode.unwrap_or(preferences.mode);

    ui.add_space(space::SM);
    ui.add(Switch::new(
        "motion",
        &mut preferences.reduced_motion,
        "Reduce motion",
    ));
    preferences
}
