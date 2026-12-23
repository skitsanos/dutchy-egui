use super::{Arc, Galley, LayoutJob, Part, lazy};

// Hard boundaries omit one source newline. Soft boundaries are contiguous.
// Section ranges index projected UTF-8 bytes, not source bytes.
pub(super) fn join(parts: &[Part], scale: f32) -> Arc<Galley> {
    if let [part] = parts {
        return part.rendered.galley.clone();
    }
    let mut job = LayoutJob::default();
    job.sections.reserve(
        parts
            .iter()
            .map(|p| p.rendered.galley.job.sections.len())
            .sum(),
    );
    job.text.reserve(
        parts
            .iter()
            .map(|p| p.rendered.galley.job.text.len() + 1)
            .sum(),
    );
    let mut children = Vec::with_capacity(parts.len());
    let mut end = 0;
    for part in parts {
        let child = &part.rendered.galley;
        job.wrap = child.job.wrap;
        if part.range.start > end
            && let Some(last) = job.sections.last_mut()
        {
            job.text.push('\n');
            last.byte_range.end.0 += 1;
        }
        end = part.range.end;
        let base = job.text.len();
        job.text.push_str(&child.job.text);
        job.sections
            .extend(child.job.sections.iter().cloned().map(|mut section| {
                section.byte_range.start.0 += base;
                section.byte_range.end.0 += base;
                section
            }));
        children.push(child.clone());
    }
    if parts.iter().any(|p| p.rendered.estimated)
        || parts
            .windows(2)
            .any(|pair| pair[0].range.end == pair[1].range.start)
    {
        lazy::join(job, parts, scale)
    } else {
        Arc::new(Galley::concat(Arc::new(job), &children, scale))
    }
}
