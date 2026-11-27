use dutchy_egui::{Activity, ActivityItem, ColumnWidth, StatusTone, Text};
use egui::{Align, Layout, Ui, vec2};

fn entries() -> [ActivityItem<'static, &'static str>; 3] {
    [
        ActivityItem::new("export", "Print archive exported", "Today, 14:32")
            .tone(StatusTone::Success)
            .description("The press-ready files and proof PDF are available in Exports."),
        ActivityItem::new(
            "review",
            "Distribution and print requirements updated",
            "Today, 13:08",
        )
        .tone(StatusTone::Info)
        .description("The production notes now include the embedded color profile."),
        ActivityItem::new("draft", "Workspace draft created", "Yesterday, 16:45")
            .tone(StatusTone::Primary),
    ]
}

pub fn show(ui: &mut Ui) {
    ui.add(Text::heading("Activity"));
    let entries = entries();
    super::section(ui, "01", "Recent updates", |ui| {
        Activity::new("updates", &entries)
            .accessible_name("Recent workspace updates")
            .show(ui);
    });

    super::section(ui, "02", "Export timeline", |ui| {
        let width = ui.available_width().min(ColumnWidth::Standard.points());
        ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
            Activity::new("timeline", &entries)
                .accessible_name("Export timeline")
                .timeline(true)
                .show(ui);
        });
    });
}
