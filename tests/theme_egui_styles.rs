//! egui's own text and table styles follow the Dutchy rules under every theme.

use dutchy_egui::{Accent, Mode, Theme};
use egui::{CornerRadius, Stroke};

#[test]
fn inline_code_and_tables_stay_square_and_flat() {
    for &accent in Accent::ALL {
        for mode in [Mode::Light, Mode::Dark] {
            let theme = Theme::new(accent, mode);
            let visuals = theme.style().visuals;
            let label = format!("{accent:?} {mode:?}");
            assert_eq!(visuals.code.bg_color, theme.palette.muted, "{label}");
            assert_eq!(visuals.code.stroke, Stroke::NONE, "{label}");
            assert_eq!(visuals.code.corner_radius, CornerRadius::ZERO, "{label}");
            assert_eq!(visuals.table.corner_radius, CornerRadius::ZERO, "{label}");
        }
    }
}
