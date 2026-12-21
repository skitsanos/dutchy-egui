//! A display-only projection. One glyph slot per source character keeps
//! TextEdit's native selection, clipboard and undo in source coordinates.
use dutchy_egui::{
    MarkdownLink,
    egui::{
        Color32, Stroke, Ui,
        text::{LayoutJob, TextFormat},
    },
    fonts,
    tokens::{Family, Leading, Palette, TextSize, Weight, border, markdown},
};
use pulldown_cmark::{Event, Options, Tag};
use std::ops::Range;

#[derive(Clone, Copy, Default, PartialEq)]
struct Style {
    heading: Option<TextSize>,
    bold: bool,
    italic: bool,
    strike: bool,
    code: bool,
    link: bool,
    bullet: bool,
    task: bool,
    indent: usize,
    align: Option<(usize, usize)>,
    marker: bool,
    hidden: bool,
}

impl Style {
    fn format(self, p: Palette) -> TextFormat {
        let size = self.heading.unwrap_or(if self.code {
            TextSize::Sm
        } else {
            TextSize::Base
        });
        let (family, weight) = match (self.code, self.heading, self.bold) {
            _ if self.task => (Family::Mono, Weight::Regular),
            (true, _, _) => (Family::Mono, Weight::Regular),
            (_, Some(_), _) => (Family::Display, Weight::Bold),
            (_, _, true) => (Family::Body, Weight::Bold),
            _ => (Family::Body, Weight::Regular),
        };
        let color = if self.task {
            Color32::TRANSPARENT
        } else if self.marker {
            p.muted_foreground
        } else if self.bullet {
            p.primary
        } else {
            p.foreground
        };
        let leading = if self.heading.is_some() {
            Leading::Tight
        } else {
            Leading::Relaxed
        };
        TextFormat {
            font_id: fonts::font_id(family, weight, size.points()),
            line_height: Some(size.points() * leading.factor()),
            color,
            italics: self.italic,
            background: if self.code {
                p.muted
            } else {
                Color32::TRANSPARENT
            },
            expand_bg: markdown::INLINE_CODE_PAD,
            underline: if self.link {
                Stroke::new(markdown::LINK_UNDERLINE, p.primary)
            } else {
                Stroke::NONE
            },
            strikethrough: if self.strike {
                Stroke::new(border::THIN, color)
            } else {
                Stroke::NONE
            },
            ..Default::default()
        }
    }
}

pub(super) struct Document {
    // Parser ranges are UTF-8 bytes. Only character boundaries are read.
    styles: Vec<Style>,
    pub tasks: Vec<usize>,
    pub links: Vec<(Range<usize>, MarkdownLink)>,
    caret: Option<usize>,
}

impl Document {
    pub fn parse(text: &str, caret: Option<usize>) -> Self {
        let mut doc = Self {
            styles: vec![Style::default(); text.len()],
            links: vec![],
            tasks: vec![],
            caret,
        };
        let options =
            Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_TABLES;
        let mut depth = 0usize;
        let mut rows = Vec::new();
        for (event, span) in super::lists::Syntax::new(text).events(options) {
            match event {
                Event::Start(Tag::Heading { level, .. }) => doc.heading(text, span, level as usize),
                Event::Start(Tag::List(_)) => depth += 1,
                Event::End(pulldown_cmark::TagEnd::List(_)) => depth -= 1,
                Event::Start(Tag::Item) => {
                    doc.item(text, span.start, depth);
                    if let Some(item) =
                        super::lists::Item::parse(text, span.start, span.end, span.start, None)
                    {
                        rows.push(item);
                    }
                }
                Event::TaskListMarker(_) => doc.task(text, span),
                Event::Start(Tag::Strong) => doc.inline(span, 2, |s| s.bold = true),
                Event::Start(Tag::Emphasis) => doc.inline(span, 1, |s| s.italic = true),
                Event::Start(Tag::Strikethrough) => {
                    let width = if text[span.clone()].starts_with("~~") {
                        2
                    } else {
                        1
                    };
                    doc.inline(span, width, |s| s.strike = true);
                }
                Event::Code(_) => {
                    let width = text[span.clone()]
                        .bytes()
                        .take_while(|b| *b == b'`')
                        .count();
                    doc.inline(span, width, |s| s.code = true);
                }
                Event::Start(Tag::CodeBlock(_)) => {
                    doc.styles[span].iter_mut().for_each(|s| s.code = true)
                }
                Event::Start(Tag::Link {
                    dest_url, title, ..
                }) => {
                    doc.link(text, span, dest_url.to_string(), title.to_string());
                }
                _ => {}
            }
        }
        doc.continuations(text, &rows);
        doc
    }

    fn continuations(&mut self, text: &str, rows: &[super::lists::Item<'_>]) {
        // Stop at the next marker so a parent never claims a child's indentation.
        for (i, item) in rows.iter().enumerate() {
            let end = rows
                .get(i + 1)
                .map_or(item.end, |next| item.end.min(next.start));
            let column = item.body_column(text);
            let mut start = item.start;
            for line in text[item.start..end].split_inclusive('\n') {
                if start != item.start
                    && line
                        .as_bytes()
                        .get(..column)
                        .is_some_and(|p| p.iter().all(|&b| b == b' '))
                    && !self.styles[start].code
                {
                    for style in &mut self.styles[start..start + column] {
                        style.align = Some((item.start, item.content));
                        style.hidden = true;
                    }
                }
                start += line.len();
            }
        }
    }

    fn item(&mut self, text: &str, offset: usize, depth: usize) {
        let at = super::lists::marker_start(text, offset);
        let start = super::lists::line_start(text, at);
        if depth > 1 && text[start..at].trim().is_empty() {
            for s in &mut self.styles[start..at] {
                s.indent = depth - 1;
                s.hidden = true;
            }
        }
        if text[at..].starts_with(['-', '+', '*']) {
            self.styles[at].bullet = self.caret != Some(at);
        }
    }

    fn task(&mut self, text: &str, span: Range<usize>) {
        self.tasks.push(span.start);
        for s in &mut self.styles[span.clone()] {
            s.task = true;
        }
        let before = text[..span.start].trim_end();
        if before.ends_with(['-', '*', '+']) {
            let start = before.len() - 1;
            self.styles[start].bullet = false;
            for s in &mut self.styles[start..span.start] {
                s.hidden = true;
            }
        }
    }

    fn marker(&mut self, range: Range<usize>, owner: &Range<usize>) {
        let reveal = self.caret.is_some_and(|c| owner.contains(&c));
        for style in &mut self.styles[range] {
            style.marker = true;
            style.hidden = !reveal;
        }
    }

    fn inline(&mut self, span: Range<usize>, width: usize, apply: impl Fn(&mut Style)) {
        if span.len() <= 2 * width {
            return;
        }
        self.styles[span.start + width..span.end - width]
            .iter_mut()
            .for_each(apply);
        self.marker(span.start..span.start + width, &span);
        self.marker(span.end - width..span.end, &span);
    }

    fn heading(&mut self, text: &str, span: Range<usize>, level: usize) {
        let size = match level {
            1 => TextSize::Xl4,
            2 => TextSize::Xl2,
            3 => TextSize::Xl,
            _ => TextSize::Lg,
        };
        for s in &mut self.styles[span.clone()] {
            s.heading = Some(size);
        }
        // A Setext heading's text can begin with `#` as well. Only an ATX
        // opening is `level` hashes followed by whitespace.
        let line = text[span.clone()].lines().next().unwrap_or_default();
        let rest = line.trim_start_matches('#');
        let body = rest.trim_start_matches([' ', '\t']);
        if line.len() - rest.len() != level || body.len() == rest.len() || body.is_empty() {
            return;
        }
        let open = span.start + line.len() - body.len();
        self.marker(span.start..open, &(span.start..open));
        let content = body.trim_end_matches([' ', '\t']);
        let title = content.trim_end_matches('#');
        if title.len() < content.len() && title.ends_with([' ', '\t']) {
            // Include the line end, so the caret there reveals the closing run.
            let close = open + title.trim_end_matches([' ', '\t']).len();
            let end = span.start + line.len();
            self.marker(close..end, &(close..end + 1));
        }
    }

    fn link(&mut self, text: &str, span: Range<usize>, href: String, title: String) {
        let raw = &text[span.clone()];
        let mut label = span.clone();
        if let Some(rest) = raw.strip_prefix('[')
            && let Some(end) = rest.find(']')
            && end > 0
            && !rest[..end].contains(['[', '\\'])
        {
            label = span.start + 1..span.start + 1 + end;
            self.marker(span.start..label.start, &span);
            self.marker(label.end..span.end, &span);
        }
        for style in &mut self.styles[label.clone()] {
            style.link = true;
        }
        self.links
            .push((span, MarkdownLink::new(href, title, text[label].to_owned())));
    }

    pub fn job(&self, text: &str, palette: Palette, ui: Option<&Ui>) -> LayoutJob {
        self.range_job(text, 0..text.len(), palette, ui)
    }

    fn range_job(
        &self,
        text: &str,
        range: Range<usize>,
        palette: Palette,
        ui: Option<&Ui>,
    ) -> LayoutJob {
        let mut job = LayoutJob::default();
        let mut start = range.start;
        while start < range.end {
            let style = self.styles[start];
            let end = text[start..range.end]
                .char_indices()
                .find(|(i, _)| self.styles[start + i] != style)
                .map_or(range.end, |(i, _)| start + i);
            let run = &text[start..end];
            let format = style.format(palette);
            if style.bullet {
                job.append("•", 0.0, format);
            } else if style.hidden {
                let hidden: String = run
                    .chars()
                    .map(|c| if c == '\n' { c } else { '\u{2060}' })
                    .collect();
                let width = if let (Some((from, to)), Some(ui)) = (style.align, ui) {
                    // Measure the actual projected bullet, number or checkbox.
                    let prefix = self.range_job(text, from..to, palette, None);
                    ui.fonts_mut(|f| f.layout_job(prefix).size().x)
                } else {
                    style.indent as f32 * markdown::MARKER_WIDTH
                };
                job.append(&hidden, width, format);
            } else {
                job.append(run, 0.0, format);
            }
            start = end;
        }
        job
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dutchy_egui::Theme;

    fn displayed(text: &str, caret: Option<usize>) -> String {
        let job = Document::parse(text, caret).job(text, Theme::default().palette, None);
        assert_eq!(text.chars().count(), job.text.chars().count());
        job.text.replace('\u{2060}', "")
    }

    #[test]
    fn only_the_active_inline_reveals_its_delimiters() {
        let text = "# Étage\n\n🐈 **bold** and *soft* with `a+b`.";
        assert_eq!(displayed(text, None), "Étage\n\n🐈 bold and soft with a+b.");
        assert_eq!(
            displayed(text, text.find("old")),
            "Étage\n\n🐈 **bold** and soft with a+b."
        );
        assert_eq!(
            displayed(text, text.find("soft")),
            "Étage\n\n🐈 bold and *soft* with a+b."
        );
    }

    #[test]
    fn heading_markers_hide_only_atx_syntax() {
        for (text, shown) in [
            ("#tag\n===", "#tag\n==="),
            ("#é\n---\n\nNext", "#é\n---\n\nNext"),
            ("#  Wide", "Wide"),
            ("## Two ##", "Two"),
            ("## Two ## \nNext", "Two\nNext"),
            ("# C#", "C#"),
            ("# Sharp \\#", "Sharp \\#"),
            ("# ", "# "),
        ] {
            assert_eq!(displayed(text, None), shown, "{text:?}");
        }
        let text = "## Two ##";
        assert_eq!(displayed(text, Some(0)), "## Two");
        assert_eq!(displayed(text, Some(text.len())), "Two ##");
    }

    #[test]
    fn literal_markers_and_incomplete_syntax_survive() {
        let text = "~~~rust\n**literal**\n~~~\n\n**unfinished";
        assert_eq!(displayed(text, None), text);
    }

    #[test]
    fn nested_runs_preserve_unicode_and_link_targets() {
        let text = "[**Café**](notes://café)\r\n\r\nNext";
        assert_eq!(displayed(text, None), "Café\r\n\r\nNext");
        assert_eq!(displayed(text, text.find("Café")), text);
    }
}
