use dutchy_egui::{ColumnWidth, DescriptionItem, DescriptionList, Text, TextColor, tokens::space};
use egui::{Align, Layout, Ui, vec2};

#[derive(Default)]
pub struct DescriptionListDemo {
    copied: Option<&'static str>,
}

impl DescriptionListDemo {
    pub fn show(&mut self, ui: &mut Ui) {
        ui.add(Text::heading("Description list"));

        super::section(ui, "01", "Release details", |ui| {
            let rows = [
                DescriptionItem::new("Project", "Project", "North Canal Atlas"),
                DescriptionItem::new("Release ID", "Release ID", "atlas-2026-11-production")
                    .copyable(true),
                DescriptionItem::new(
                    "Storage path",
                    "Storage path",
                    "exports/north-canal-atlas/production/illustrations-and-print-layouts/press-ready.zip",
                )
                .copyable(true),
                DescriptionItem::new(
                    "Distribution note",
                    "Distribution and print requirements",
                    "The archive includes full-size illustrations, print layouts, and a proof PDF for the production team. Keep the original color profiles when opening the press files.",
                ),
            ];
            let result = DescriptionList::new("release-details", &rows)
                .accessible_name("Release details")
                .show(ui);
            if let Some(key) = result.copied {
                self.copied = Some(key);
            }
            if let Some(key) = self.copied {
                ui.add_space(space::SM);
                ui.add(Text::new(format!("Copied {key}")).color(TextColor::Muted));
            }
        });

        super::section(ui, "02", "Narrow layout", |ui| {
            let width = ui.available_width().min(ColumnWidth::Standard.points());
            ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
                let rows = [
                    DescriptionItem::new("format", "Master format", "Print-ready PDF/X-4"),
                    DescriptionItem::new(
                        "profile",
                        "Embedded color profile for print",
                        "PSO Coated v3 (FOGRA51)",
                    ),
                ];
                DescriptionList::new("narrow-details", &rows)
                    .accessible_name("Print details")
                    .show(ui);
            });
        });
    }
}
