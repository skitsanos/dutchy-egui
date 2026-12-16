use pulldown_cmark::{Event, Options, Parser};
use std::ops::Range;

/// Keep separators outside edit ranges so deleting a heading cannot join its neighbors.
pub(crate) fn ranges(source: &str) -> Vec<Range<usize>> {
    let mut blocks = Vec::new();
    let mut depth = 0usize;
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS | Options::ENABLE_STRIKETHROUGH;
    for (event, span) in Parser::new_ext(source, options).into_offset_iter() {
        if depth == 0 {
            let end = span.start + source[span.clone()].trim_end_matches(['\r', '\n']).len();
            if end > span.start {
                blocks.push(span.start..end);
            }
        }
        match event {
            Event::Start(_) => depth += 1,
            Event::End(_) => depth -= 1,
            _ => {}
        }
    }
    if blocks.is_empty() {
        blocks.push(0..source.len());
    }
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keeps_nested_blocks_together() {
        let s = "# Café\r\n\r\n- [ ] α\r\n- [x] β\r\n\r\n~~~rust\n\n## literal\n~~~\n";
        let parts: Vec<_> = ranges(s).into_iter().map(|r| &s[r]).collect();
        assert_eq!(
            parts,
            ["# Café", "- [ ] α\r\n- [x] β", "~~~rust\n\n## literal\n~~~"]
        );
    }
    #[test]
    fn preserves_separators_and_unicode() {
        let mut s = "🐈\r\n\r\nhello\r\n\r\n# 終\n".to_string();
        s.replace_range(ranges(&s)[1].clone(), "hé");
        assert_eq!(s, "🐈\r\n\r\nhé\r\n\r\n# 終\n");
    }
    #[test]
    fn blank_documents_are_editable() {
        assert_eq!(ranges("").first(), Some(&(0..0)));
        assert_eq!(ranges("  ").first(), Some(&(0..2)));
    }
}
