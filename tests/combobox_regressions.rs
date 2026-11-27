//! Regression coverage for Combobox suggestion identity, dismissal and idle work.

mod common;

use dutchy_egui::{Accent, Combobox, Input, Modal, Mode, Theme};
use egui::{
    Event, Key,
    accesskit::{Action, ActionData, ActionRequest, Role},
};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use std::{cell::Cell, rc::Rc};

const NAME: &str = "City";
const OUTSIDE: &str = "Outside";
const AMSTERDAM: &str = "Amsterdam";
const MODAL: &str = "Covering form";

#[derive(Default)]
struct State {
    city: String,
    outside: String,
    catalog: Catalog,
    modal_open: bool,
    commits: Vec<(String, Option<usize>)>,
}

#[derive(Default)]
enum Catalog {
    #[default]
    Initial,
    Reordered,
    Removed,
}

fn harness(theme: Theme, scale: f32) -> Harness<'static, State> {
    Harness::builder()
        .with_size([500.0, 500.0])
        .with_pixels_per_point(scale)
        .with_context_setup(move |ctx| common::install(ctx, theme.with_reduced_motion(true)))
        .build_ui_state(
            |ui, state: &mut State| {
                let suggestions: &[&str] = match state.catalog {
                    Catalog::Initial => &[AMSTERDAM, "Rotterdam", "Utrecht"],
                    Catalog::Reordered => &["Rotterdam", AMSTERDAM, "Utrecht"],
                    Catalog::Removed => &["Rotterdam", "Utrecht"],
                };
                let result = Combobox::new("city", &mut state.city, suggestions)
                    .accessible_name(NAME)
                    .show(ui);
                if result.committed {
                    state.commits.push((state.city.clone(), result.suggestion));
                }
                ui.add(Input::new("outside", &mut state.outside).accessible_name(OUTSIDE));
                Modal::new("cover", &mut state.modal_open, MODAL).show(ui.ctx(), |ui| {
                    ui.label("A modal over the form.");
                });
            },
            State::default(),
        )
}

fn press(h: &mut Harness<'_, State>, key: Key) {
    h.key_press(key);
    h.run_steps(3);
}

fn pick_amsterdam(h: &mut Harness<'_, State>) {
    h.get_by_role_and_label(Role::EditableComboBox, NAME)
        .focus();
    h.run_steps(2);
    press(h, Key::ArrowDown);
    let active = h
        .get_by_role_and_label(Role::EditableComboBox, NAME)
        .accesskit_node()
        .active_descendant()
        .expect("the arrow key highlights a suggestion");
    let amsterdam = h.get_by_role_and_label(Role::ListBoxOption, AMSTERDAM);
    assert_eq!(active.id(), amsterdam.accesskit_node().id());
}

#[test]
fn reordered_suggestion_keeps_its_identity_and_reports_the_current_index() {
    let mut h = harness(Theme::default(), 1.0);
    pick_amsterdam(&mut h);
    h.state_mut().catalog = Catalog::Reordered;
    h.run_steps(3);
    press(&mut h, Key::Enter);
    assert_eq!(h.state().commits, [(AMSTERDAM.to_owned(), Some(1))]);
}

#[test]
fn removed_suggestion_leaves_enter_to_commit_the_typed_text() {
    let mut h = harness(Theme::default(), 1.0);
    pick_amsterdam(&mut h);
    h.state_mut().catalog = Catalog::Removed;
    h.run_steps(3);
    press(&mut h, Key::Enter);
    assert_eq!(h.state().commits, [(String::new(), None)]);
}

#[test]
fn assistive_focus_transfer_closes_the_popup_without_stealing_focus_back() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut h = harness(Theme::new(Accent::Orange, mode), scale);
        pick_amsterdam(&mut h);
        h.get_by_label(OUTSIDE).focus();
        h.run_steps(3);
        assert!(h.get_by_label(OUTSIDE).is_focused());
        let popup_remained = h.query_by_role(Role::ListBox).is_some();
        press(&mut h, Key::Escape);
        assert_eq!(
            (popup_remained, h.get_by_label(NAME).is_focused()),
            (false, false)
        );
        assert!(h.state().commits.is_empty());
    }
}

#[test]
fn a_modal_dismisses_the_popup_and_blocks_queued_assistive_edits() {
    let mut h = harness(Theme::default(), 1.0);
    pick_amsterdam(&mut h);
    let (option_node, option_tree) = h
        .get_by_role_and_label(Role::ListBoxOption, AMSTERDAM)
        .accesskit_node()
        .locate();
    let (editor_node, editor_tree) = h
        .get_by_role_and_label(Role::EditableComboBox, NAME)
        .accesskit_node()
        .locate();
    h.state_mut().modal_open = true;
    h.run_steps(3);
    assert!(h.state().modal_open);
    let popup_remained = h.query_by_role(Role::ListBox).is_some();
    h.event(Event::AccessKitActionRequest(ActionRequest {
        target_node: option_node,
        target_tree: option_tree,
        action: Action::Click,
        data: None,
    }));
    h.event(Event::AccessKitActionRequest(ActionRequest {
        target_node: editor_node,
        target_tree: editor_tree,
        action: Action::SetValue,
        data: Some(ActionData::Value("Unwanted edit".into())),
    }));
    h.run_steps(3);
    assert_eq!(
        (
            popup_remained,
            h.state().city.as_str(),
            h.state().commits.len()
        ),
        (false, "", 0)
    );

    press(&mut h, Key::Escape);
    pick_amsterdam(&mut h);
    h.get_by_role_and_label(Role::ListBoxOption, AMSTERDAM)
        .click_accesskit();
    h.run_steps(3);
    assert_eq!(h.state().commits, [(AMSTERDAM.to_owned(), Some(0))]);
}

#[test]
fn escape_closes_the_modal_on_the_first_press() {
    let mut h = harness(Theme::default(), 1.0);
    pick_amsterdam(&mut h);
    h.state_mut().modal_open = true;
    h.run_steps(3);
    assert!(h.state().modal_open);
    press(&mut h, Key::Escape);
    assert!(!h.state().modal_open);
    assert!(h.state().commits.is_empty());
}

#[test]
fn a_closed_combobox_reads_suggestions_only_when_opened() {
    struct Suggestion(&'static str, Rc<Cell<usize>>);

    impl AsRef<str> for Suggestion {
        fn as_ref(&self) -> &str {
            self.1.set(self.1.get() + 1);
            self.0
        }
    }

    let reads = Rc::new(Cell::new(0));
    let catalog = ["Staging", "Production"].map(|name| Suggestion(name, reads.clone()));
    let mut h = Harness::builder()
        .with_context_setup(|ctx| common::install(ctx, Theme::default()))
        .build_ui_state(
            move |ui, text| {
                Combobox::new("environment", text, &catalog)
                    .accessible_name("Environment")
                    .show(ui);
            },
            "stg".to_owned(),
        );
    h.run_steps(3);
    assert_eq!(reads.get(), 0);
    assert!(h.query_by_role(Role::ListBox).is_none());
    h.get_by_label("Environment").click();
    h.run_steps(3);
    assert!(reads.get() > 0);
    h.get_by_role_and_label(Role::ListBoxOption, "Staging");
}
