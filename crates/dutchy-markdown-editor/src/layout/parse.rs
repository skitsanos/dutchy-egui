use super::{Document, Event, Options, Row, Tag};
impl Document {
    pub(super) fn parse_from(&mut self, text: &str, from: usize) {
        let doc = self;
        let options =
            Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_TABLES;
        let mut nesting = 0;
        let mut depth = 0usize;
        let mut rows = Vec::new();
        let mut code = Vec::new();
        for (event, span) in crate::lists::Syntax::new(&text[from..]).events(options) {
            let span = from + span.start..from + span.end;
            match &event {
                Event::Start(_) => {
                    nesting += 1;
                    doc.blocks.observe(&event, span.clone(), nesting);
                }
                Event::End(_) => nesting -= 1,
                _ => {}
            }
            match event {
                Event::Start(Tag::Heading { level, .. }) => doc.heading(text, span, level as usize),
                Event::Start(Tag::List(_)) => depth += 1,
                Event::End(pulldown_cmark::TagEnd::List(_)) => depth -= 1,
                Event::Start(Tag::Item) => {
                    doc.item(text, span.start, depth);
                    if let Some(row) = Row::parse(text, span) {
                        rows.push(row);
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
                    code.push(crate::lists::line_start(text, span.start)..span.end);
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
        doc.continuations(text, from, &rows, &code);
    }
}
