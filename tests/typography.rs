//! Text transformation, wrapping, and real-font contracts.

mod common;

use dutchy_egui::{Accent, Leading, Mode, Text, TextSize, Theme, Tracking};
#[cfg(feature = "bundled-fonts")]
use dutchy_egui::{Family, Weight};
use egui::accesskit::Role;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

#[test]
fn unicode_transform_keeps_layout_ranges_valid() {
    let theme = Theme::default();
    let text = Text::new("Straße café — こんにちは")
        .uppercase(true)
        .size(TextSize::Xl)
        .tracking(Tracking::Widest)
        .leading(Leading::Relaxed);
    let job = text.layout_job(&theme, 240.0);
    job.debug_sanity_check();
    assert_eq!(job.text, "STRASSE CAFÉ — こんにちは");
    assert_eq!(job.sections[0].format.extra_letter_spacing, 2.0);
    assert_eq!(job.sections[0].format.line_height, Some(32.5));
    assert_eq!(job.wrap.max_width, 240.0);
}

#[test]
fn long_text_wraps_within_the_allocated_width() {
    let mut harness = Harness::builder().with_size([240.0, 320.0])
        .with_context_setup(|ctx| common::install(ctx, Theme::default()))
        .build_ui(|ui| {
            let available = ui.available_width();
            let response = ui.add(Text::new("A longer paragraph must wrap within a narrow content column without extending the window."));
            assert!(response.rect.width() <= available + 1.0);
            assert!(response.rect.height() > 24.0);
        });
    harness.run();
}

#[test]
fn explicit_headings_expose_the_original_name_and_level_on_one_node() {
    let mut h = Harness::builder()
        .with_context_setup(|ctx| common::install(ctx, Theme::default()))
        .build_ui(|ui| {
            ui.add(Text::heading("Straße café").heading_level(1));
            ui.add(
                Text::new("Find a style")
                    .size(TextSize::Xs)
                    .heading_level(2),
            );
            ui.add(Text::label("Studio card").heading_level(3));
            ui.add(Text::heading("Studio wordmark"));
            ui.add(
                Text::heading("Display sample")
                    .heading_level(2)
                    .heading_level(0),
            );
        });
    h.run();

    let headings = h.query_all_by_role(Role::Heading).collect::<Vec<_>>();
    assert_eq!(headings.len(), 3);
    for (heading, (name, accesskit_level)) in
        headings
            .iter()
            .zip([("Straße café", 0), ("Find a style", 1), ("Studio card", 2)])
    {
        let node = heading.accesskit_node();
        assert_eq!(node.data().label(), Some(name));
        assert_eq!(node.level(), Some(accesskit_level), "{name}");
        assert_eq!(node.data().value(), None);
    }
    for text in ["Studio wordmark", "Display sample"] {
        let label = h.get_by_role_and_label(Role::Label, text);
        assert_eq!(label.accesskit_node().level(), None);
    }
}

#[test]
fn heading_level_leaves_the_layout_and_size_the_same() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let theme = Theme::new(Accent::Orange, mode);
        let text = Text::heading("Type with purpose.").size(TextSize::Xl2);
        let heading = text.clone().heading_level(2);
        assert_eq!(
            heading.layout_job(&theme, 160.0),
            text.layout_job(&theme, 160.0)
        );
        let mut h = Harness::builder()
            .with_size([240.0, 320.0])
            .with_pixels_per_point(scale)
            .with_context_setup(move |ctx| common::install(ctx, theme))
            .build_ui(|ui| {
                let label = ui.add(text.clone());
                let heading = ui.add(heading.clone());
                assert_eq!(heading.rect.size(), label.rect.size());
            });
        h.run();
    }
}

#[cfg(feature = "bundled-fonts")]
#[test]
fn static_weights_have_distinct_real_glyph_metrics() {
    let mut harness = Harness::builder()
        .with_context_setup(|ctx| common::install(ctx, Theme::default()))
        .build_ui(|ui| {
            for family in [Family::Body, Family::Display] {
                let widths: Vec<_> = [
                    Weight::Regular,
                    Weight::Medium,
                    Weight::SemiBold,
                    Weight::Bold,
                ]
                .into_iter()
                .map(|weight| {
                    let job = Text::new("Hamburgefontsiv")
                        .family(family)
                        .weight(weight)
                        .size(TextSize::Xl4)
                        .layout_job(&Theme::default(), f32::INFINITY);
                    ui.fonts_mut(|fonts| fonts.layout_job(job).size().x)
                })
                .collect();
                assert!(
                    widths.windows(2).all(|pair| pair[0] != pair[1]),
                    "{family:?}: {widths:?}"
                );
            }
        });
    harness.run();
}

#[cfg(feature = "bundled-fonts")]
#[test]
fn extending_fonts_retains_host_faces_and_is_idempotent() {
    let mut definitions = egui::FontDefinitions::empty();
    definitions.font_data.insert(
        "host".into(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/fonts/Body-Regular.ttf"
        ))),
    );
    definitions
        .families
        .insert(egui::FontFamily::Proportional, vec!["host".into()]);
    dutchy_egui::fonts::extend(&mut definitions);
    let once = definitions.clone();
    dutchy_egui::fonts::extend(&mut definitions);
    assert_eq!(definitions, once);
    assert_eq!(
        definitions.families[&egui::FontFamily::Proportional]
            .last()
            .map(String::as_str),
        Some("host")
    );
    let regular = dutchy_egui::fonts::font_family(Family::Body, Weight::Regular);
    let bold = dutchy_egui::fonts::font_family(Family::Body, Weight::Bold);
    assert_ne!(definitions.families[&regular], definitions.families[&bold]);
}
