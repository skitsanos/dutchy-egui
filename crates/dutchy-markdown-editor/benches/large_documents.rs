//! Headless frame timings. Run with cargo bench -p dutchy-markdown-editor --bench large_documents.
use dutchy_egui::{
    Theme,
    egui::{self, Event, Key, Modifiers},
};
use dutchy_markdown_editor::MarkdownEditor;
use std::time::{Duration, Instant};

fn document(kb: usize) -> String {
    use std::fmt::Write as _;
    let mut text = String::from("Field notes for the morning crossing.\n\n");
    for i in 1.. {
        writeln!(text, "## Crossing {i}\n\nA **morning** trip with *bikes*, café stops and [notes](https://example.org/{i}).\n\n1. Record sounds\n   - [ ] Bell {i}\n   - [x] Ramp\n2. Save the track\n").unwrap();
        if text.len() >= kb * 1000 {
            break;
        }
    }
    text
}

struct Lab {
    ctx: egui::Context,
    editor: MarkdownEditor,
    text: String,
    width: f32,
    scroll: f32,
    height: f32,
    rows: usize,
}

impl Lab {
    fn new(kb: usize) -> Self {
        let ctx = egui::Context::default();
        dutchy_egui::install(&ctx, Theme::default());
        Self {
            ctx,
            editor: MarkdownEditor::new("bench"),
            text: document(kb),
            width: 850.,
            scroll: 0.,
            height: 0.,
            rows: 0,
        }
    }

    fn frame(&mut self, events: Vec<Event>) -> Duration {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(self.width, 720.),
            )),
            events,
            ..Default::default()
        };
        let start = Instant::now();
        let mut out = self.ctx.run_ui(input, |ui| {
            let result = egui::ScrollArea::vertical()
                .vertical_scroll_offset(self.scroll)
                .show(ui, |ui| {
                    self.editor.show(ui, &mut self.text);
                });
            self.height = result.content_size.y;
        });
        out.textures_delta.clear();
        self.rows = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some(t.galley.rows.len()),
                _ => None,
            })
            .max()
            .unwrap_or_default();
        std::hint::black_box(self.ctx.tessellate(out.shapes, out.pixels_per_point));
        start.elapsed()
    }

    fn median(&mut self, events: &[Event]) -> f64 {
        let mut samples: Vec<_> = (0..11).map(|_| self.frame(events.to_vec())).collect();
        samples.sort_unstable();
        ms(samples[5])
    }
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.
}

// Exercise separated regions before revisiting them in the same order.
// Run separately so these measurements don't warm up the editing benchmark.
fn jumps(lab: &mut Lab, open: f64, focus: f64) {
    let offsets = [
        0.50, 0.13, 0.87, 0.26, 0.74, 0.38, 0.62, 0.96, 0.06, 0.45, 0.80,
    ];
    let mut visit = || {
        let mut frames = offsets.map(|fraction| {
            lab.scroll = lab.height * fraction;
            lab.frame(vec![])
        });
        let middle = ms(frames[0]);
        frames.sort_unstable();
        (middle, ms(frames[5]), ms(frames[10]))
    };
    let (middle, first, worst) = visit();
    let (_, revisit, _) = visit();
    let mut wheel = [Duration::ZERO; 60];
    for frame in &mut wheel {
        lab.scroll += 80.;
        *frame = lab.frame(vec![]);
    }
    wheel.sort_unstable();
    println!(
        "bytes open focus middle first_median first_max revisit_median wheel_median wheel_p95 wheel_max (ms)"
    );
    println!(
        "{} {open:.3} {focus:.3} {middle:.3} {first:.3} {worst:.3} {revisit:.3} {:.3} {:.3} {:.3}",
        lab.text.len(),
        ms(wheel[30]),
        ms(wheel[56]),
        ms(wheel[59])
    );
}

#[path = "support/mixed.rs"]
mod mixed;

#[path = "support/edit.rs"]
mod edit;
fn main() {
    if std::env::var_os("DUTCHY_BENCH_NESTED").is_some() {
        return edit::nested();
    }
    if std::env::var_os("DUTCHY_BENCH_STRUCTURAL").is_some() {
        return edit::isolated();
    }
    if std::env::var_os("DUTCHY_BENCH_EDIT").is_some() {
        return edit::run();
    }
    if std::env::var_os("DUTCHY_BENCH_MIXED").is_some() {
        for case in mixed::CASES {
            let mut lab = Lab::new(200);
            lab.text = mixed::sample(case);
            println!("{case}");
            block(&mut lab);
        }
        return;
    }
    standard();
}

fn standard() {
    let fixture =
        std::env::var_os("DUTCHY_BENCH_NOTE").map(|path| std::fs::read_to_string(path).unwrap());
    if std::env::var_os("DUTCHY_BENCH_BLOCK").is_some() {
        let mut lab = Lab::new(200);
        if let Some(text) = fixture {
            lab.text = text;
        }
        block(&mut lab);
        return;
    }
    let jump_run = std::env::var_os("DUTCHY_BENCH_JUMPS").is_some();
    if !jump_run {
        println!(
            "bytes    open   reflow     idle     jump   scroll    caret   typing   focus   rows (milliseconds, including tessellation)"
        );
    }
    for kb in [5, 20, 50, 100, 200] {
        if jump_run && kb != 200 {
            continue;
        }
        let mut lab = Lab::new(kb);
        if let Some(text) = &fixture {
            lab.text = text.clone();
        }
        let bytes = lab.text.len();
        let open = ms(lab.frame(vec![]));
        if std::env::var_os("DUTCHY_BENCH_OPEN_ONLY").is_some() {
            println!("{bytes:6} {open:8.2}");
            if fixture.is_some() {
                break;
            }
            continue;
        }
        // Force distinct wrap widths, as during a window resize.
        let mut widths = Vec::new();
        for step in 0..11 {
            lab.width = 500. + step as f32 * 35.;
            widths.push(lab.frame(vec![]));
        }
        widths.sort_unstable();
        let reflow = ms(widths[5]);
        let id = egui::Id::unique("bench").with("document");
        lab.ctx.memory_mut(|m| m.request_focus(id));
        let focus = ms(lab.frame(vec![]));
        lab.frame(vec![]);
        let idle = lab.median(&[]);
        if jump_run {
            jumps(&mut lab, open, focus);
            continue;
        }
        lab.scroll = lab.height * 0.5;
        let jump = ms(lab.frame(vec![]));
        let mut frames = Vec::new();
        for step in 0..11 {
            lab.scroll = lab.height * 0.5 + (step + 1) as f32 * 80.;
            frames.push(lab.frame(vec![]));
        }
        let rows = lab.rows;
        frames.sort_unstable();
        let scroll = ms(frames[5]);
        lab.scroll = 0.;
        lab.frame(vec![]);
        let arrow = [true, false].map(|pressed| Event::Key {
            key: Key::ArrowRight,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
        let caret = lab.median(&arrow);
        let typing = lab.median(&[Event::Text("x".into())]);
        assert_eq!(lab.text.len(), bytes + 11);
        assert!(lab.text.chars().skip(11).take(11).all(|c| c == 'x'));
        println!(
            "{bytes:6} {open:8.2} {reflow:8.2} {idle:8.2} {jump:8.2} {scroll:8.2} {caret:8.2} {typing:8.2} {focus:8.2} {rows:6}"
        );
        if fixture.is_some() {
            break;
        }
    }
}

// Separate passive opening, indexing and reflow after focus. A cold jump
// includes layout and tessellation of the newly visible text.
fn block(lab: &mut Lab) {
    let open = ms(lab.frame(vec![]));
    let id = egui::Id::unique("bench").with("document");
    lab.ctx.memory_mut(|m| m.request_focus(id));
    let focus = ms(lab.frame(vec![]));
    let mut resize = [Duration::ZERO; 7];
    for (step, frame) in resize.iter_mut().enumerate() {
        lab.width = 500. + 50. * step as f32;
        *frame = lab.frame(vec![]);
    }
    resize.sort_unstable();
    lab.scroll = lab.height * 0.5;
    let jump = ms(lab.frame(vec![]));
    let idle = lab.median(&[]);
    println!("bytes open focus resize_median middle idle (ms)");
    println!(
        "{} {open:.3} {focus:.3} {:.3} {jump:.3} {idle:.3}",
        lab.text.len(),
        ms(resize[3])
    );
}
