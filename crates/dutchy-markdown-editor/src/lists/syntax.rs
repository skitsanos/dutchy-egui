//! An empty first child cannot interrupt its parent's paragraph in CommonMark.
//! Parse it as a populated row while editing, keeping the host's source intact.
use pulldown_cmark::{Event, Options, Parser, Tag};
use std::ops::Range;

pub(crate) struct Syntax<'a> {
    source: std::borrow::Cow<'a, str>,
    inserted: Vec<usize>,
}

impl<'a> Syntax<'a> {
    pub(crate) fn new(text: &'a str) -> Self {
        #[cfg(test)]
        PARSED.set(PARSED.get() + text.len());
        let mut source = String::new();
        let mut inserted = Vec::new();
        let mut copied = 0;
        // Only probe markers inside an existing item. An indented dash
        // following ordinary prose may be a Setext heading underline.
        let mut parents = std::iter::once_with(|| Parser::new(text).into_offset_iter())
            .flatten()
            .filter_map(|(event, span)| matches!(event, Event::Start(Tag::Item)).then_some(span))
            .peekable();
        let mut offset = 0;
        for line in text.split_inclusive('\n') {
            let start = offset;
            offset += line.len();
            let body = line.trim_end_matches(['\r', '\n']);
            if !body.starts_with([' ', '\t'])
                || !matches!(body.trim_start(), "1. " | "1) " | "- " | "+ " | "* ")
            {
                continue;
            }
            while parents.next_if(|span| span.end <= start).is_some() {}
            if parents.peek().is_some_and(|span| span.start < start) {
                let end = start + body.len();
                source.push_str(&text[copied..end]);
                inserted.push(source.len());
                source.push('x');
                copied = end;
            }
        }
        if inserted.is_empty() {
            return Self {
                source: text.into(),
                inserted,
            };
        }
        source.push_str(&text[copied..]);
        Self {
            source: source.into(),
            inserted,
        }
    }

    pub(crate) fn events(
        &self,
        options: Options,
    ) -> impl Iterator<Item = (Event<'_>, Range<usize>)> {
        let original = |at| at - self.inserted.partition_point(|&pos| pos < at);
        Parser::new_ext(&self.source, options)
            .into_offset_iter()
            .map(move |(event, span)| (event, original(span.start)..original(span.end)))
    }
}

#[cfg(test)]
thread_local! {
    pub(crate) static PARSED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
