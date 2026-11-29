use dutchy_egui::{
    Badge, BadgeVariant, Card, CardPadding, CardVariant, ColumnWidth, DataTable, ResponsiveGrid,
    Spacing, Sparkline, Stat, StatsGrid, StatsLayout, TableAlign, TableColumn, TableColumnWidth,
    TableDensity, Text, TextColor, TextSize, Trend, TrendDirection, tokens::space,
};
use egui::Ui;

struct Metric {
    name: &'static str,
    value: &'static str,
    change: &'static str,
    direction: TrendDirection,
    samples: &'static [f64],
    summary: &'static str,
}

const METRICS: [Metric; 3] = [
    Metric {
        name: "Request volume",
        value: "12,680",
        change: "+52%",
        direction: TrendDirection::Up,
        samples: &[
            8342., 8600., 8170., 9240., 10018., 9820., 11760., 10940., 11900., 13220., 12450.,
            12680.,
        ],
        summary: "Hourly requests rose from 8,342 to 12,680, peaking at 13,220.",
    },
    Metric {
        name: "Error rate",
        value: "0.8%",
        change: "−0.4 pp",
        direction: TrendDirection::Down,
        samples: &[1.2, 1.0, 1.2, 1.4, 2.8, 2.3, 1.3, 1.0, 0.7, 0.8, 0.7, 0.8],
        summary: "Errors peaked at 2.8% early in the period and ended at 0.8%.",
    },
    Metric {
        name: "P95 latency",
        value: "218 ms",
        change: "−22 ms",
        direction: TrendDirection::Down,
        samples: &[
            240.,
            244.,
            226.,
            232.,
            257.,
            281.,
            f64::NAN,
            249.,
            221.,
            222.,
            214.,
            218.,
        ],
        summary: "P95 latency peaked at 281 milliseconds and ended at 218. One hourly sample is missing.",
    },
];

struct Service {
    name: &'static str,
    requests: &'static str,
    healthy: bool,
}

const SERVICES: [Service; 3] = [
    Service {
        name: "Atlas API",
        requests: "7,480",
        healthy: true,
    },
    Service {
        name: "Relay worker",
        requests: "3,200",
        healthy: false,
    },
    Service {
        name: "Harbor files",
        requests: "2,000",
        healthy: true,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Column {
    Name,
    Requests,
    Status,
}

pub fn show(ui: &mut Ui) {
    ui.add(
        Text::heading("Service health")
            .size(TextSize::Xl4)
            .heading_level(1),
    );
    ui.add(Text::new("Fictional service metrics over the last 12 hours.").color(TextColor::Muted));
    ui.add_space(space::LG);
    let columns = if ui.available_width() >= 3.0 * ColumnWidth::Standard.points() + 2.0 * space::LG
    {
        3
    } else {
        1
    };
    let stats = METRICS.each_ref().map(|metric| {
        Stat::new(metric.name, metric.value).trend(Trend::new(metric.change, metric.direction))
    });
    ui.add(
        StatsGrid::new("service-metrics", &stats)
            .columns(columns)
            .layout(StatsLayout::Compact)
            .accessible_name("Current service metrics"),
    );

    ui.add_space(space::XXL);
    ui.add(
        Text::heading("Hourly trends")
            .size(TextSize::Xl2)
            .heading_level(2),
    );
    ResponsiveGrid::new("service-trends")
        .columns(columns)
        .min_column_width(ColumnWidth::Standard)
        .gap(Spacing::Lg)
        .show(
            ui,
            &METRICS,
            |metric| metric.name,
            |ui, metric| {
                Card::new()
                    .variant(CardVariant::Bordered)
                    .padding(CardPadding::Small)
                    .show(ui, |ui| {
                        Card::title(ui, metric.name);
                        ui.add(Sparkline::new(
                            metric.samples,
                            format!("{} trend", metric.name),
                            metric.summary,
                        ));
                    });
            },
        );

    ui.add_space(space::XXL);
    ui.add(
        Text::heading("Services")
            .size(TextSize::Xl2)
            .heading_level(2),
    );
    services(ui);
}

fn services(ui: &mut Ui) {
    let columns = [
        TableColumn::new(Column::Name, "Service").width(TableColumnWidth::Flexible(124.0)),
        TableColumn::new(Column::Requests, "Requests")
            .width(TableColumnWidth::Flexible(108.0))
            .align(TableAlign::Right),
        TableColumn::new(Column::Status, "Status").width(TableColumnWidth::Flexible(116.0)),
    ];
    DataTable::new("service-status", &columns, &SERVICES)
        .accessible_name("Service status")
        .density(TableDensity::Compact)
        .show(
            ui,
            |row| row.name,
            |ui, row, column| {
                match column {
                    Column::Name => ui.add(Text::new(row.name)),
                    Column::Requests => ui.add(Text::new(row.requests)),
                    Column::Status => {
                        let (label, variant) = if row.healthy {
                            ("Healthy", BadgeVariant::Success)
                        } else {
                            ("Degraded", BadgeVariant::Warning)
                        };
                        ui.add(Badge::new(label).variant(variant))
                    }
                };
            },
        );
}
