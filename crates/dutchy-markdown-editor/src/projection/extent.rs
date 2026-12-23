//! Reserve a stable scroll range without padding any measured text.
//! Only offscreen estimates can absorb a correction. Their capacity is
//! bounded relative to the original estimate, never the last adjustment.
use super::{Part, Projection};
use dutchy_egui::tokens::{Leading, TextSize};

const TOLERANCE: f32 = 0.125;

impl Projection {
    // The title and introductory list often have very different density
    // from the body. Estimate the rest from complete lines in the lookahead.
    pub(crate) fn opening_space(&mut self, sample: &str, bytes: usize) -> f32 {
        if let Some((len, space)) = self.opening
            && len == bytes
        {
            return space;
        }
        let end = self.source.len();
        // A passive prefix inside a long block need not end at a newline.
        let body = sample[end..].strip_prefix('\n').unwrap_or_default();
        let height = self.galley.rect.height();
        let density = match body.rsplit_once('\n') {
            Some((lines, _)) if lines.len() >= end => {
                let advance = self.probe.rows[0].glyphs[0].advance_width;
                let scale = self.probe.pixels_per_point;
                let points = lines
                    .split('\n')
                    .map(|line| {
                        let wraps = (visible_len(line, line.chars().count()) as f32 * advance
                            / self.width.max(1.))
                        .ceil()
                        .max(1.);
                        wraps * line_height(line, scale)
                    })
                    .sum::<f32>();
                points / (lines.len() + 1) as f32
            }
            _ => height / end as f32,
        };
        let space = (density * (bytes - end) as f32).round();
        self.opening = Some((bytes, space));
        space
    }

    pub(super) fn target(&self, source: &str) -> Option<f32> {
        let height = self.galley.rect.height();
        if self.source == source {
            Some(height)
        } else if let Some((len, space)) = self.opening
            && len == source.len()
            && source.starts_with(&self.source)
        {
            Some(height + space)
        } else {
            None
        }
    }
}

// A link destination can occupy several source lines' worth of width,
// even though only its label wraps in live view. Skip simple inline URLs
// without asking the Markdown parser to revisit every offscreen group.
pub(super) fn visible_len(mut line: &str, mut len: usize) -> usize {
    while let Some((head, tail)) = line.split_once("](") {
        let Some((url, rest)) = tail.split_once(')') else {
            break;
        };
        if head.contains('[') {
            len -= url.chars().count() + 4;
        }
        line = rest;
    }
    len
}

pub(super) fn line_height(line: &str, scale: f32) -> f32 {
    let line = line.trim_start();
    let rest = line.trim_start_matches('#');
    let level = line.len() - rest.len();
    let height = if (1..=6).contains(&level) && rest.starts_with([' ', '\t']) {
        crate::layout::heading_size(level).points() * Leading::Tight.factor()
    } else {
        TextSize::Base.points() * Leading::Relaxed.factor()
    };
    (height * scale).round() / scale
}

impl Part {
    fn capacity(&self, grow: bool) -> f32 {
        if !self.rendered.estimated {
            return 0.;
        }
        let raw = self.rendered.galley.rect.height();
        let limit = if grow { 1. + TOLERANCE } else { 1. - TOLERANCE };
        let remaining = (raw * limit - self.height).trunc();
        if grow {
            remaining.max(0.)
        } else {
            remaining.min(0.)
        }
    }
}

// Prefer estimates below the window, so the reader's paragraph stays
// put. Near the end we can instead use earlier groups and pin the reader.
pub(super) fn balance(parts: &mut [Part], target: f32, bottom: f32) {
    let last = parts.last().unwrap();
    let delta = target - (last.top + last.height);
    if delta.abs() < 0.01 {
        return;
    }
    let split = parts.partition_point(|p| p.top <= bottom);
    let (before, after) = parts.split_at_mut(split);
    let mut rest = distribute(after, delta);
    // When little room remains below, borrow from the nearest unvisited
    // groups first. Distant, already visited regions keep their offsets.
    for part in before.iter_mut().rev() {
        if rest.abs() < 0.5 {
            break;
        }
        let limit = part.capacity(rest > 0.);
        let change = rest.round().clamp(-limit.abs(), limit.abs());
        part.height += change;
        rest -= change;
    }
}

fn distribute(parts: &mut [Part], delta: f32) -> f32 {
    let available = parts.iter().map(|p| p.capacity(delta > 0.)).sum::<f32>();
    if available == 0. || delta == 0. {
        return delta;
    }
    let fraction = (delta / available).min(1.);
    // Carry rounding error into the next estimate. Avoid accumulating a
    // sub-point offset per group as a long note is traversed.
    let mut carry = 0.;
    for part in parts {
        let capacity = part.capacity(delta > 0.);
        if capacity != 0. {
            carry += capacity * fraction;
            let adjustment = carry.round();
            part.height += adjustment;
            carry -= adjustment;
        }
    }
    delta - fraction * available + carry
}
