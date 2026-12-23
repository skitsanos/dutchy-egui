//! egui paints selections one glyph per character. Preserve shaping on both
//! sides of a ligature by breaking only the joins that hide selectable ink.
use egui::{
    Galley, Ui,
    text::{ByteIndex, LayoutJob, LayoutSection},
};
use std::sync::Arc;
use unicode_segmentation::UnicodeSegmentation as _;

/// Lay out editable or selectable text with separate ink and caret stops
/// for ligatures such as `—>`, `ffi` and `!=`. Grapheme clusters stay intact.
/// Kerning is retained within the runs on either side of each broken join.
///
/// Dutchy's fields use this pass. A custom [`egui::TextEdit::layouter`]
/// can call it in place of `Fonts::layout_job`. The returned galley owns
/// the adjusted layout sections.
pub fn layout_editable(ui: &Ui, job: LayoutJob) -> Arc<Galley> {
    let mut galley = ui.fonts_mut(|f| f.layout_job(job));
    // Breaking one operator can expose an overlapping one (*** followed
    // by / becomes */). Bound the work even for unusual host fonts.
    for _ in 0..2 {
        let cuts = cuts(&galley);
        if cuts.is_empty() {
            break;
        }
        let mut job = LayoutJob::clone(&galley.job);
        split(&mut job, &cuts);
        if job.sections.len() == galley.job.sections.len() {
            break;
        }
        galley = ui.fonts_mut(|f| f.layout_job(job));
    }
    galley
}

fn cuts(galley: &Galley) -> Vec<usize> {
    let text = galley.text();
    let mut chars = text.char_indices();
    let mut cuts = vec![];
    for row in &galley.rows {
        for glyph in &row.glyphs {
            // A cluster may repeat its base character in the glyph stream.
            // Count source bytes even when a placeholder differs.
            let Some((at, c)) = chars.next() else {
                return vec![];
            };
            if glyph.chr == c && glyph.uv_rect.is_nothing() && visible(c) {
                // Proportional faces emit zero-width continuations after the ink.
                // The code face leaves full-width empty cells before the ink.
                let cut = if glyph.advance_width == 0.0 {
                    at
                } else {
                    at + c.len_utf8()
                };
                cuts.push(cut);
            }
        }
        if row.ends_with_newline {
            chars.next();
        }
    }
    cuts.dedup();
    cuts.retain(|&at| at > 0 && at < text.len());
    if !cuts.is_empty() && !text.is_ascii() {
        let mut boundaries = text.grapheme_indices(true).map(|(at, _)| at).peekable();
        cuts.retain(|cut| {
            while boundaries.next_if(|at| at < cut).is_some() {}
            boundaries.peek() == Some(cut)
        });
    }
    cuts
}

// Format controls deliberately have no ink. In particular Markdown hides
// source delimiters with word joiners.
fn visible(c: char) -> bool {
    !c.is_whitespace()
        && !c.is_control()
        && !matches!(c, '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
}

/// Start a new section at each of the ascending `cuts`.
fn split(job: &mut LayoutJob, cuts: &[usize]) {
    let mut sections: Vec<LayoutSection> = Vec::with_capacity(job.sections.len() + cuts.len());
    let mut next = 0;
    for mut section in std::mem::take(&mut job.sections) {
        while cuts
            .get(next)
            .is_some_and(|&c| c <= section.byte_range.start.0)
        {
            next += 1;
        }
        while let Some(&cut) = cuts.get(next).filter(|&&c| c < section.byte_range.end.0) {
            let mut head = section.clone();
            head.byte_range.end = ByteIndex(cut);
            sections.push(head);
            section.byte_range.start = ByteIndex(cut);
            section.leading_space = 0.0;
            next += 1;
        }
        sections.push(section);
    }
    job.sections = sections;
}

#[cfg(all(test, feature = "bundled-fonts"))]
mod tests {
    use super::*;
    use crate::{
        Theme, fonts,
        tokens::{Family, Weight},
    };
    use egui::Color32;

    const MONO: (Family, Weight) = (Family::Mono, Weight::Regular);
    const BODY: (Family, Weight) = (Family::Body, Weight::Regular);
    const HEAD: (Family, Weight) = (Family::Display, Weight::Bold);

    /// `text` in one face, laid out for editing at a display scale.
    fn galley(text: &str, (family, weight): (Family, Weight), scale: f32) -> Arc<Galley> {
        let ctx = egui::Context::default();
        crate::install(&ctx, Theme::default());
        ctx.set_pixels_per_point(scale);
        let mut galley = None;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let font = fonts::font_id(family, weight, 16.0);
            let job = LayoutJob::simple(text.to_owned(), font, Color32::BLACK, 600.0);
            galley = Some(layout_editable(ui, job));
        });
        output.textures_delta.clear();
        galley.expect("the frame ran")
    }

    /// The horizontal position of every caret stop on the first row.
    fn stops(galley: &Galley) -> Vec<f32> {
        let row = &galley.rows[0];
        let mut stops: Vec<f32> = row.glyphs.iter().map(|g| g.pos.x).collect();
        stops.push(row.size.x);
        stops
    }

    #[test]
    fn every_character_keeps_its_own_glyph_and_caret_stop() {
        for (face, text) in [
            (MONO, "***a** x **b***"),
            (MONO, "a != b"),
            (MONO, "<!-- note --> ***/ ---"),
            (MONO, "::www.example.org//path"),
            (BODY, "a -> b and c <-- d"),
            (BODY, "x->y => z"),
            (BODY, "a —> b <— c"),
            (HEAD, "Office attic shuffle"),
        ] {
            for scale in [1.0, 1.5, 2.0] {
                let galley = galley(text, face, scale);
                assert!(
                    galley.rows[0]
                        .glyphs
                        .iter()
                        .all(|g| g.chr.is_whitespace() || !g.uv_rect.is_nothing()),
                    "{text:?} at {scale}"
                );
                let stops = stops(&galley);
                assert!(stops.windows(2).all(|w| w[0] < w[1]), "{text:?} {stops:?}");
            }
        }
    }

    #[test]
    fn a_selection_colours_exactly_its_own_characters() {
        use egui::text::{CCursor, CCursorRange};
        let selected = 1..14;
        let mut galley = galley("***a** x **b***", MONO, 1.0);
        let visuals = egui::Visuals::default();
        let range = CCursorRange::two(CCursor::new(selected.start), CCursor::new(selected.end));
        egui::text_selection::visuals::paint_text_selection(&mut galley, &visuals, &range, None);
        let row = &galley.rows[0];
        let ends = row.glyphs.iter().skip(1).map(|g| g.first_vertex as usize);
        let ends = ends.chain([row.visuals.glyph_vertex_range.end]);
        for (i, (glyph, end)) in row.glyphs.iter().zip(ends).enumerate() {
            let ink = &row.visuals.mesh.vertices[glyph.first_vertex as usize..end];
            assert_eq!(ink.is_empty(), glyph.chr == ' ', "glyph {i}");
            let lit = ink
                .iter()
                .all(|v| v.color == visuals.selection.stroke.color);
            assert_eq!(lit, selected.contains(&i) || ink.is_empty(), "glyph {i}");
        }
    }

    #[test]
    fn only_shared_glyph_boundaries_are_split() {
        let plain = "Plain words, kept (whole) in 1 run.";
        for face in [MONO, BODY, HEAD] {
            assert_eq!(galley(plain, face, 1.0).job.sections.len(), 1);
        }
        // Only the boundary between ! and = needs to break.
        assert_eq!(galley("a!=b kept", MONO, 1.0).job.sections.len(), 2);
    }

    #[test]
    fn marks_emoji_and_other_scripts_keep_their_shaping() {
        // A decomposed accent, a flag and a keycap each hold several
        // characters in one glyph on purpose.
        for text in [
            "cafe\u{301} noir",
            "🇳🇱 vlag",
            "1\u{fe0f}\u{20e3} stap",
            "Привет — мир",
        ] {
            for face in [MONO, BODY] {
                assert_eq!(galley(text, face, 1.0).job.sections.len(), 1, "{text:?}");
            }
        }
        // An ASCII word beside them is still split, and no cut lands inside
        // a character.
        let text = "café->x 🇳🇱";
        let job = &galley(text, MONO, 1.0).job;
        assert!(job.sections.len() > 1);
        assert!(
            job.sections
                .iter()
                .all(|s| text.is_char_boundary(s.byte_range.start.0))
        );
    }

    #[test]
    fn a_split_job_keeps_its_text_and_formats() {
        let font = fonts::font_id(Family::Mono, Weight::Regular, 16.0);
        let mut job = LayoutJob::simple("ab!=cd".to_owned(), font, Color32::RED, 100.0);
        job.sections[0].leading_space = 4.0;
        let whole = job.sections[0].clone();
        split(&mut job, &[2, 3]);
        let ranges: Vec<_> = job
            .sections
            .iter()
            .map(|s| s.byte_range.start.0..s.byte_range.end.0)
            .collect();
        assert_eq!(ranges, [0..2, 2..3, 3..6]);
        assert!(job.sections.iter().all(|s| s.format == whole.format));
        let spaces: Vec<f32> = job.sections.iter().map(|s| s.leading_space).collect();
        assert_eq!(spaces, [4.0, 0.0, 0.0]);
    }

    #[test]
    fn unrelated_pairs_keep_their_kerning_inside_the_same_word() {
        for scale in [1.0, 1.5, 2.0] {
            for (face, text) in [(BODY, "AV->To"), (BODY, "AV—>To"), (HEAD, "AVffiTo")] {
                let shaped = galley(text, face, scale);
                let row = &shaped.rows[0];
                assert_eq!(
                    row.glyphs[0].advance_width,
                    galley("AV", face, scale).rows[0].glyphs[0].advance_width,
                    "{text}"
                );
                assert_eq!(
                    row.glyphs[row.glyphs.len() - 2].advance_width,
                    galley("To", face, scale).rows[0].glyphs[0].advance_width,
                    "{text}"
                );
            }
        }
    }

    #[test]
    fn mixed_clusters_do_not_hide_a_later_ligature() {
        let prefix = "e\u{301}🇳🇱1\u{fe0f}\u{20e3}👨‍👩‍👧‍👦";
        let text = format!("{prefix}AV—>To");
        let g = galley(&text, BODY, 1.);
        let cuts: Vec<_> = g
            .job
            .sections
            .iter()
            .skip(1)
            .map(|s| s.byte_range.start.0)
            .collect();
        assert_eq!(cuts, [text.find('>').unwrap()]);
    }
}
