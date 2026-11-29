use std::borrow::Cow;

use egui::{Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Widget, WidgetInfo};

use crate::tokens::{border, metrics};

/// A read-only line chart for one borrowed series of evenly spaced samples.
///
/// Non-finite values break the line. Finite values set the vertical range
/// for this view, with a flat series centered. The supplied name and summary
/// describe the chart as a single image to accessibility clients.
#[must_use = "Add the sparkline to a Ui"]
pub struct Sparkline<'a> {
    samples: &'a [f64],
    name: Cow<'a, str>,
    summary: Cow<'a, str>,
    width: Option<f32>,
}

impl<'a> Sparkline<'a> {
    /// Borrow the samples and supply a name and a plain-text description of the trend.
    pub fn new(
        samples: &'a [f64],
        name: impl Into<Cow<'a, str>>,
        summary: impl Into<Cow<'a, str>>,
    ) -> Self {
        Self {
            samples,
            name: name.into(),
            summary: summary.into(),
            width: None,
        }
    }

    /// Set a preferred width in points, capped by the available width.
    /// By default the chart fills the available width.
    pub fn width(mut self, points: f32) -> Self {
        if points.is_finite() {
            self.width = Some(points.max(0.0));
        }
        self
    }

    fn desired_width(&self, available: f32) -> f32 {
        let preferred = self.width.unwrap_or_else(|| {
            if available.is_finite() {
                available
            } else {
                metrics::SPARKLINE_WIDTH
            }
        });
        preferred.min(available).max(0.0)
    }
}

impl Widget for Sparkline<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let width = self.desired_width(ui.available_width());
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(width, metrics::SPARKLINE_HEIGHT), Sense::hover());
        response.widget_info(|| {
            WidgetInfo::labeled(egui::accesskit::Role::Image, response.enabled(), &self.name)
        });
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_description(self.summary.as_ref());
        });

        let plot = rect.shrink(metrics::SPARKLINE_MARKER / 2.0);
        if plot.is_positive()
            && ui.is_rect_visible(rect)
            && let Some(range) = Range::of(self.samples)
        {
            let stroke = Stroke::new(border::STANDARD, ui.visuals().text_color());
            paint(&ui.painter_at(rect), plot, self.samples, range, stroke);
        }
        response
    }
}

struct Range {
    min: f64,
    span: f64,
    factor: f64,
}

impl Range {
    fn of(samples: &[f64]) -> Option<Self> {
        let (min, max) = samples
            .iter()
            .copied()
            .filter(|v| v.is_finite())
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(min, max), sample| {
                (min.min(sample), max.max(sample))
            });
        if !min.is_finite() {
            return None;
        }
        // Halve the operands when even two finite extremes would overflow.
        let factor = if (max - min).is_finite() { 1.0 } else { 0.5 };
        let min = min * factor;
        Some(Self {
            min,
            span: max * factor - min,
            factor,
        })
    }

    fn fraction(&self, sample: f64) -> f32 {
        if self.span == 0.0 {
            0.5
        } else {
            ((sample * self.factor - self.min) / self.span) as f32
        }
    }
}

fn paint(painter: &Painter, plot: Rect, samples: &[f64], range: Range, stroke: Stroke) {
    let pixel_columns = (plot.width() * painter.pixels_per_point()).ceil() as usize;
    let group_size = samples.len().div_ceil(pixel_columns.max(1)).max(1);
    let point = |index: usize, value| {
        let x = if samples.len() == 1 {
            plot.center().x
        } else {
            egui::lerp(plot.x_range(), index as f32 / (samples.len() - 1) as f32)
        };
        egui::pos2(
            x,
            egui::lerp(plot.bottom()..=plot.top(), range.fraction(value)),
        )
    };
    // Each group covers at most one physical pixel column. A group without a
    // finite sample breaks the line; narrower gaps cannot show and join.
    let mut segment = Vec::new();
    for (group, samples) in samples.chunks(group_size).enumerate() {
        let start = group * group_size;
        let Some(indices) = extrema(samples) else {
            flush(painter, &mut segment, stroke);
            continue;
        };
        segment.push(point(start + indices[0], samples[indices[0]]));
        for pair in indices.windows(2) {
            if pair[0] != pair[1] {
                segment.push(point(start + pair[1], samples[pair[1]]));
            }
        }
    }
    flush(painter, &mut segment, stroke);
}

/// Draw a segment as a line, or as a square marker for an isolated value.
fn flush(painter: &Painter, segment: &mut Vec<Pos2>, stroke: Stroke) {
    match segment.as_slice() {
        [] => {}
        [center] => {
            let side = egui::Vec2::splat(metrics::SPARKLINE_MARKER);
            painter.rect_filled(Rect::from_center_size(*center, side), 0, stroke.color);
        }
        _ => {
            painter.add(Shape::line(std::mem::take(segment), stroke));
        }
    }
    segment.clear();
}

/// The first, lowest, highest and last finite samples, in time order.
fn extrema(samples: &[f64]) -> Option<[usize; 4]> {
    let mut finite = samples
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, sample)| sample.is_finite());
    let (first, value) = finite.next()?;
    let (mut low, mut high, mut last) = ((first, value), (first, value), first);
    for (i, sample) in finite {
        if sample < low.1 {
            low = (i, sample);
        }
        if sample > high.1 {
            high = (i, sample);
        }
        last = i;
    }
    Some([first, low.0.min(high.0), low.0.max(high.0), last])
}
