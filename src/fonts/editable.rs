//! Text shaping may draw several characters with one glyph: `->` in body
//! text, `ffi` in headings, `***` and `!=` in the code face. A text field
//! measures and colours a selection one character at a time, so a word
//! shaped that way is shaped again one character at a time. A layout section
//! is one shaping run.
use egui::{
    Galley, Ui,
    text::{ByteIndex, LayoutJob, LayoutSection},
};
use std::sync::Arc;

/// Lay out `job` for a text field, so that the caret and the selection follow
/// single characters.
///
/// Words in which the font joined ASCII characters into one glyph lose that
/// ligature. Every other word keeps its shaping, as does text outside ASCII:
/// accents, emoji sequences and other scripts. Dutchy's own fields use this;
/// call it from a custom [`egui::TextEdit::layouter`] in place of
/// `Fonts::layout_job`. The job of the returned galley holds the sections
/// that were laid out.
pub fn layout_editable(ui: &Ui, job: LayoutJob) -> Arc<Galley> {
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let cuts = cuts(galley.text(), &joined(&galley));
    if cuts.is_empty() {
        return galley;
    }
    let mut job = LayoutJob::clone(&galley.job);
    split(&mut job, &cuts);
    ui.fonts_mut(|f| f.layout_job(job))
}

/// Byte offsets of the characters that were drawn by a neighbour's glyph.
fn joined(galley: &Galley) -> Vec<usize> {
    let mut chars = galley.text().char_indices();
    let mut found = vec![];
    for row in &galley.rows {
        for glyph in &row.glyphs {
            // The galley holds one glyph for each character. Trust no offset
            // if that ever stops being true.
            let Some((at, c)) = chars.next().filter(|(_, c)| *c == glyph.chr) else {
                return vec![];
            };
            if c.is_ascii_graphic() && glyph.uv_rect.is_nothing() {
                found.push(at);
            }
        }
        if row.ends_with_newline {
            chars.next();
        }
    }
    found
}

/// Every boundary inside the ASCII words that hold a joined character.
fn cuts(text: &str, joined: &[usize]) -> Vec<usize> {
    let bytes = text.as_bytes();
    let mut cuts = vec![];
    let mut done = 0;
    for &at in joined {
        if at < done {
            continue;
        }
        let outside = |b: &u8| !b.is_ascii_graphic();
        let start = bytes[..at].iter().rposition(outside).map_or(0, |i| i + 1);
        let end = bytes[at..]
            .iter()
            .position(outside)
            .map_or(bytes.len(), |i| at + i);
        cuts.extend(start + 1..end);
        done = end;
    }
    cuts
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
            (HEAD, "Office attic shuffle"),
        ] {
            for scale in [1.0, 1.5, 2.0] {
                let galley = galley(text, face, scale);
                assert_eq!(joined(&galley), [], "{text:?} at {scale}");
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
    fn only_words_with_a_shared_glyph_are_split() {
        let plain = "Plain words, kept (whole) in 1 run.";
        for face in [MONO, BODY, HEAD] {
            assert_eq!(galley(plain, face, 1.0).job.sections.len(), 1);
        }
        // `a`, `!`, `=`, then `b` with the untouched remainder.
        assert_eq!(galley("a!=b kept", MONO, 1.0).job.sections.len(), 4);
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
}
