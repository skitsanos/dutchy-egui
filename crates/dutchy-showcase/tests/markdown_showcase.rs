//! The Markdown showcase page: navigation, accessibility, host-reported links,
//! heading demotion and live source edits through the public example.

mod common;
use dutchy_showcase::gallery;

use dutchy_egui::Theme;
use egui::accesskit::Role;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

fn showcase() -> Harness<'static, gallery::Showcase> {
    let mut harness = Harness::builder()
        .with_size([1200.0, 1600.0])
        .with_theme(egui::Theme::Light)
        .build_eframe(|cc| {
            common::install(&cc.egui_ctx, Theme::default().with_reduced_motion(true));
            gallery::Showcase {
                reduced_motion: true,
                page: gallery::Page::Markdown,
                ..Default::default()
            }
        });
    harness.run();
    harness
}

#[test]
fn markdown_page_is_reachable_and_accessible() {
    let mut harness = Harness::builder()
        .with_size([1200.0, 940.0])
        .with_theme(egui::Theme::Light)
        .build_eframe(|cc| {
            common::install(&cc.egui_ctx, Theme::default().with_reduced_motion(true));
            gallery::Showcase {
                reduced_motion: true,
                ..Default::default()
            }
        });
    harness.run();
    harness
        .get_by_role_and_label(Role::ListBoxOption, "Overview")
        .focus();
    harness.run();
    harness.event(egui::Event::Text("markdown".into()));
    harness.run_steps(3);
    assert_eq!(harness.state().page, gallery::Page::Markdown);
    harness.get_by_role_and_label(Role::ListBoxOption, "Markdown");
    harness.check_accessibility();
    harness.get_by_role_and_label(Role::Document, "Release notes");
    std::fs::create_dir_all(concat!(env!("CARGO_TARGET_TMPDIR"), "/visual-proof")).unwrap();
    harness
        .render()
        .unwrap()
        .save(concat!(
            env!("CARGO_TARGET_TMPDIR"),
            "/visual-proof/markdown-showcase.png"
        ))
        .unwrap();
}

#[test]
fn showcase_reports_links_demotes_headings_and_follows_source_edits() {
    let mut harness = showcase();
    assert_eq!(
        harness
            .get_by_role_and_label(Role::Heading, "Release notes")
            .accesskit_node()
            .level(),
        Some(1)
    );
    harness
        .get_by_role_and_label(Role::Link, "the web design system")
        .click();
    harness.run();
    let links = &harness.state().markdown.links;
    assert_eq!(links.len(), 1);
    assert_eq!(
        links[0].href,
        "https://github.com/skitsanos/dutchy-design-system"
    );
    assert!(
        harness
            .output()
            .platform_output
            .commands
            .iter()
            .all(|command| !matches!(command, egui::OutputCommand::OpenUrl(_))),
        "the showcase reports links instead of opening them"
    );
    harness
        .get_by_role_and_label(Role::Switch, "Demote headings one level")
        .click();
    harness.run();
    assert_eq!(
        harness
            .get_by_role_and_label(Role::Heading, "Release notes")
            .accesskit_node()
            .level(),
        Some(2)
    );
    harness.state_mut().markdown.source = "# Edited\n\nFresh text.\n".into();
    harness.run();
    harness.get_by_role_and_label(Role::Heading, "Edited");
    assert!(
        harness
            .query_by_role_and_label(Role::Heading, "Release notes")
            .is_none()
    );
    harness.get_by_label("Fresh text.");
}

#[test]
fn editor_page_updates_host_and_resets_sample() {
    let mut h = showcase();
    h.get_by_role_and_label(Role::ListBoxOption, "Markdown Editor")
        .click();
    h.run();
    assert_eq!(h.state().page, gallery::Page::MarkdownEditor);
    let initial = h.state().markdown_editor.source.clone();
    h.get_by_role_and_label(Role::MultilineTextInput, "Markdown")
        .focus();
    h.run();
    h.event(egui::Event::Text("edited".into()));
    h.run();
    assert!(h.state().markdown_editor.source.contains("edited"));
    h.get_by_label("Reset sample").click();
    h.run();
    assert_eq!(h.state().markdown_editor.source, initial);
    h.check_accessibility();
    std::fs::create_dir_all(concat!(env!("CARGO_TARGET_TMPDIR"), "/visual-proof")).unwrap();
    h.render()
        .unwrap()
        .save(concat!(
            env!("CARGO_TARGET_TMPDIR"),
            "/visual-proof/editor.png"
        ))
        .unwrap();
}

#[test]
fn editor_reveals_only_the_active_span_across_themes() {
    for (mode, scale) in [
        (dutchy_egui::Mode::Light, 1.0),
        (dutchy_egui::Mode::Dark, 2.0),
    ] {
        let mut h = Harness::builder()
            .with_size([980.0, 780.0])
            .with_pixels_per_point(scale)
            .build_eframe(move |cc| {
                let mut host = gallery::Showcase {
                    reduced_motion: true,
                    page: gallery::Page::MarkdownEditor,
                    mode,
                    ..Default::default()
                };
                common::install(&cc.egui_ctx, host.theme());
                host.markdown_editor.source = "**First** and *second*".into();
                host
            });
        h.run();
        let displayed = |h: &Harness<'_, gallery::Showcase>| {
            common::galleys(&h.output().shapes)
                .into_iter()
                .find(|g| g.text().contains("First"))
                .unwrap()
                .text()
                .replace('\u{2060}', "")
        };
        assert_eq!(displayed(&h), "First and second");
        h.get_by_role_and_label(Role::MultilineTextInput, "Markdown")
            .focus();
        h.run();
        h.key_press(egui::Key::ArrowRight);
        h.run();
        assert_eq!(displayed(&h), "**First** and second");
        h.get_by_label("Edit source").click();
        h.run();
        assert_eq!(displayed(&h), "**First** and *second*");
        h.check_accessibility();
    }
}

#[test]
fn nested_tasks_render_and_update_the_showcase_document() {
    for (mode, scale) in [
        (dutchy_egui::Mode::Light, 1.0),
        (dutchy_egui::Mode::Dark, 1.5),
    ] {
        let mut h = Harness::builder()
            .with_size([1100.0, 1100.0])
            .with_pixels_per_point(scale)
            .with_render_cursor(false)
            .build_eframe(move |cc| {
                let host = gallery::Showcase {
                    reduced_motion: true,
                    page: gallery::Page::MarkdownEditor,
                    mode,
                    ..Default::default()
                };
                common::install(&cc.egui_ctx, host.theme());
                host
            });
        h.run();
        let name = "Listen for the bicycle bells.";
        let task = h.get_by_role_and_label(Role::CheckBox, name);
        let rect = task.rect();
        let parent = h
            .get_by_role_and_label(Role::CheckBox, "Record the evening crossing.")
            .rect();
        assert!(rect.left() >= parent.right());
        let before = h.render().unwrap();
        h.get_by_role_and_label(Role::CheckBox, name).click();
        h.run();
        let after = h.render().unwrap();
        let x = ((rect.left() + rect.width() * 0.25) * scale) as u32;
        let y = ((rect.top() + rect.height() * 0.25) * scale) as u32;
        assert_ne!(before.get_pixel(x, y), after.get_pixel(x, y));
        assert!(
            h.state()
                .markdown_editor
                .source
                .contains("    - [x] Listen for the bicycle bells.")
        );
        assert!(
            h.state()
                .markdown_editor
                .source
                .contains("- [ ] Record the evening crossing.")
        );
        h.check_accessibility();
    }
}

#[test]
fn editor_shortcuts_are_discoverable_without_changing_the_note() {
    let mut h = showcase();
    h.get_by_role_and_label(Role::ListBoxOption, "Markdown Editor")
        .click();
    h.run();
    let source = h.state().markdown_editor.source.clone();
    h.get_by_role_and_label(Role::Button, "Keyboard shortcuts")
        .focus();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    h.get_by_role_and_label(Role::Document, "Editor shortcut reference");
    h.get_by_role_and_label(Role::Heading, "Live lists");
    h.check_accessibility();
    h.get_by_role_and_label(Role::Button, "Keyboard shortcuts")
        .click();
    h.run();
    assert!(
        h.query_by_role_and_label(Role::Document, "Editor shortcut reference")
            .is_none()
    );
    assert_eq!(h.state().markdown_editor.source, source);
}
