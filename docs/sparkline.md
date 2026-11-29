# Sparkline

`Sparkline` draws a compact trend over one host-owned slice of evenly spaced
`f64` samples. It borrows the current data on each frame. The host supplies a
short chart name and a plain-text summary of what the chart communicates.

```rust
use dutchy_egui::{Sparkline, egui};

fn error_rate(ui: &mut egui::Ui, samples: &[f64], summary: &str) {
    ui.add(Sparkline::new(samples, "Hourly error rate", summary));
}
```

Finite samples set the vertical range for each chart. A flat series sits in
the middle. Non-finite samples leave gaps in their original positions, and a
finite value with no neighboring finite sample draws as a square. An empty
series or one with only gaps keeps its space without drawing a line. When
samples outnumber the physical columns touched by the plot, each column
keeps its first, last, low and high finite values in time order. The chart
groups samples by their screen x position using the display scale and the
egui layer transform, including zoom and pan in a Scene. A column whose
samples are all missing breaks the line.

The line uses the current surface's text color and the shared two-point
stroke. The chart fills the available width by default. Set
`.width(points)` for a preferred width within that space. The chart exposes
one named image with the summary as its description, and it is skipped by Tab.

Use it with a [Stat](stats-empty-states.md) for the latest value and a
[DataTable](data-tables.md) when users need exact figures. Sampling,
aggregation and the summary stay with the host. Open **Sparklines** in
Showcase for a dashboard with three metrics and their service records.
