//! Free text with ranked suggestions: commits, acceptance, dismissal and semantics.
mod common;
use dutchy_egui::{Combobox, Input, Theme};
use egui::{Event, ImeEvent, Key, Modifiers, accesskit::Role};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

const CITIES: [&str; 4] = ["Rotterdam", "Amsterdam", "Utrecht", "Amersfoort"];

#[derive(Default)]
struct State {
    city: String,
    /// The text at each commit and the suggestion it came from, if any.
    commits: Vec<(String, Option<usize>)>,
    changes: usize,
    outside: String,
    disabled: bool,
    inserted: bool,
    no_suggestions: bool,
}

fn harness() -> Harness<'static, State> {
    Harness::builder()
        .with_size([500.0, 500.0])
        .with_context_setup(|ctx| common::install(ctx, Theme::default().with_reduced_motion(true)))
        .build_ui_state(
            |ui, state: &mut State| {
                if state.inserted {
                    ui.label("Inserted context");
                }
                let suggestions: &[&str] = if state.no_suggestions { &[] } else { &CITIES };
                let result = Combobox::new("city", &mut state.city, suggestions)
                    .accessible_name("City")
                    .enabled(!state.disabled)
                    .show(ui);
                state.changes += usize::from(result.response.changed());
                if result.committed {
                    state.commits.push((state.city.clone(), result.suggestion));
                }
                ui.add(Input::new("outside", &mut state.outside).accessible_name("Outside"));
            },
            State::default(),
        )
}

fn focused(text: &str) -> Harness<'static, State> {
    let mut h = harness();
    h.get_by_label("City").focus();
    h.run_steps(2);
    if !text.is_empty() {
        h.get_by_label("City").type_text(text);
        h.run_steps(4);
    }
    h
}

fn option<'a>(h: &'a Harness<'_, State>, label: &'a str) -> Option<egui_kittest::Node<'a>> {
    h.query_by_role_and_label(Role::ListBoxOption, label)
}

fn listed(h: &Harness<'_, State>) -> Vec<String> {
    let mut rows: Vec<_> = CITIES
        .iter()
        .filter_map(|city| option(h, city).map(|node| (node.rect().top(), (*city).to_owned())))
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.into_iter().map(|(_, city)| city).collect()
}

fn is_open(h: &Harness<'_, State>) -> bool {
    h.query_by_role(Role::ListBox).is_some()
}

fn press(h: &mut Harness<'_, State>, key: Key) {
    h.key_press(key);
    h.run_steps(3);
}

fn editor_keeps_focus(h: &Harness<'_, State>) -> bool {
    h.get_by_label("City").accesskit_node().is_focused_in_tree()
}

#[test]
fn typing_ranks_suggestions_and_enter_commits_the_text_as_typed() {
    let mut h = focused("ams");
    assert_eq!(listed(&h), ["Amsterdam", "Amersfoort"]);
    let editor = h.get_by_label("City");
    assert!(
        editor.accesskit_node().active_descendant().is_none(),
        "no suggestion is picked until the user moves to one"
    );
    press(&mut h, Key::Enter);
    assert_eq!(h.state().city, "ams");
    assert_eq!(h.state().commits, [("ams".to_owned(), None)]);
    assert!(!is_open(&h) && editor_keeps_focus(&h));
}

#[test]
fn arrow_keys_pick_a_suggestion_and_enter_accepts_it() {
    let mut h = focused("ams");
    let changes = h.state().changes;
    press(&mut h, Key::ArrowDown);
    let first = option(&h, "Amsterdam").unwrap().accesskit_node().id();
    let active = |h: &Harness<'_, State>| {
        h.get_by_label("City")
            .accesskit_node()
            .active_descendant()
            .map(|node| node.id())
    };
    assert_eq!(active(&h), Some(first));
    assert_eq!(h.state().city, "ams", "moving does not edit the text");
    press(&mut h, Key::ArrowDown);
    press(&mut h, Key::ArrowDown);
    assert_eq!(active(&h), Some(first), "movement wraps");
    press(&mut h, Key::Enter);
    assert_eq!(h.state().city, "Amsterdam");
    assert_eq!(h.state().commits, [("Amsterdam".to_owned(), Some(1))]);
    assert_eq!(h.state().changes, changes + 1, "acceptance is a change");
    assert!(!is_open(&h) && editor_keeps_focus(&h));
    h.get_by_label("City").type_text("x");
    h.run_steps(4);
    assert_eq!(
        h.state().city,
        "Amsterdamx",
        "the caret ends after the text"
    );
}

#[test]
fn arrow_up_starts_from_the_last_suggestion_and_editing_drops_the_pick() {
    let mut h = focused("");
    press(&mut h, Key::ArrowUp);
    assert_eq!(listed(&h), CITIES, "a blank text lists the host order");
    let last = option(&h, "Amersfoort").unwrap().accesskit_node().id();
    let editor = h.get_by_label("City");
    assert_eq!(
        editor
            .accesskit_node()
            .active_descendant()
            .map(|node| node.id()),
        Some(last)
    );
    h.get_by_label("City").type_text("u");
    h.run_steps(4);
    assert!(
        h.get_by_label("City")
            .accesskit_node()
            .active_descendant()
            .is_none()
    );
    press(&mut h, Key::Enter);
    assert_eq!(h.state().commits, [("u".to_owned(), None)]);
}

#[test]
fn suggestions_hide_when_nothing_matches_and_the_text_still_commits() {
    let mut h = focused("zzz");
    assert!(!is_open(&h));
    assert!(h.query_by_label("No matches").is_none());
    let editor = h.get_by_label("City");
    assert!(
        !editor
            .accesskit_node()
            .data()
            .is_expanded()
            .unwrap_or(false)
    );
    press(&mut h, Key::Enter);
    assert_eq!(h.state().commits, [("zzz".to_owned(), None)]);
}

#[test]
fn a_pointer_choice_fills_the_text_and_keeps_editor_focus() {
    let mut h = harness();
    h.get_by_label("City").click();
    h.run_steps(4);
    assert_eq!(listed(&h), CITIES);
    option(&h, "Utrecht").unwrap().click();
    h.run_steps(3);
    assert_eq!(h.state().city, "Utrecht");
    assert_eq!(h.state().commits, [("Utrecht".to_owned(), Some(2))]);
    assert!(!is_open(&h) && editor_keeps_focus(&h));
}

#[test]
fn escape_and_tab_close_the_suggestions_without_changing_the_text() {
    let mut h = focused("ut");
    assert!(is_open(&h));
    press(&mut h, Key::Escape);
    assert!(!is_open(&h) && editor_keeps_focus(&h));
    assert_eq!(h.state().city, "ut");
    press(&mut h, Key::ArrowDown);
    assert!(is_open(&h));
    press(&mut h, Key::Tab);
    assert!(!is_open(&h));
    assert!(h.get_by_label("Outside").is_focused());
    assert_eq!(h.state().city, "ut");
    assert!(h.state().commits.is_empty(), "leaving is not a commit");
}

#[test]
fn the_editor_is_an_editable_combobox_that_controls_its_list() {
    let mut h = focused("ut");
    let editor = h.get_by_label("City");
    let node = editor.accesskit_node();
    assert_eq!(node.role(), Role::EditableComboBox);
    assert_eq!(node.data().is_expanded(), Some(true));
    let list = h.get_by_role_and_label(Role::ListBox, "City suggestions");
    assert!(
        node.controls()
            .any(|controlled| controlled.id() == list.accesskit_node().id())
    );
    h.check_accessibility();
    press(&mut h, Key::Escape);
    let editor = h.get_by_label("City");
    assert_eq!(editor.accesskit_node().data().is_expanded(), Some(false));
}

#[test]
fn ime_confirmation_and_a_held_enter_do_not_commit_twice() {
    let mut h = focused("");
    h.input_mut().events = vec![Event::Ime(ImeEvent::Preedit {
        text: "ut".into(),
        active_range_chars: None,
    })];
    h.run_steps(2);
    let enter = |repeat| Event::Key {
        key: Key::Enter,
        physical_key: Some(Key::Enter),
        pressed: true,
        repeat,
        modifiers: Modifiers::NONE,
    };
    h.input_mut().events = vec![Event::Ime(ImeEvent::Commit("ut".into())), enter(false)];
    h.run_steps(2);
    h.key_up(Key::Enter);
    h.run_steps(2);
    assert_eq!(h.state().city, "ut");
    assert!(
        h.state().commits.is_empty(),
        "Enter confirmed the composition"
    );
    h.input_mut().events = vec![enter(false)];
    h.run_steps(2);
    for _ in 0..3 {
        h.input_mut().events = vec![enter(true)];
        h.run_steps(2);
    }
    assert_eq!(h.state().commits, [("ut".to_owned(), None)]);
}

#[test]
fn without_suggestions_it_is_a_text_field_that_commits_on_enter() {
    let mut h = harness();
    h.state_mut().no_suggestions = true;
    h.get_by_label("City").focus();
    h.run_steps(2);
    h.get_by_label("City").type_text("Delft");
    h.run_steps(3);
    press(&mut h, Key::ArrowDown);
    assert!(!is_open(&h));
    press(&mut h, Key::Enter);
    assert_eq!(h.state().commits, [("Delft".to_owned(), None)]);
    assert!(editor_keeps_focus(&h));
}

#[test]
fn inserted_siblings_keep_focus_and_a_disabled_combobox_cannot_edit() {
    let mut h = focused("ut");
    let id = h.get_by_label("City").accesskit_node().id();
    h.state_mut().inserted = true;
    h.run_steps(2);
    assert_eq!(h.get_by_label("City").accesskit_node().id(), id);
    assert!(editor_keeps_focus(&h) && is_open(&h));
    h.state_mut().disabled = true;
    h.run_steps(2);
    assert!(!is_open(&h));
    assert!(h.get_by_label("City").accesskit_node().is_disabled());
    h.get_by_label("City").type_text("x");
    press(&mut h, Key::Enter);
    assert_eq!(h.state().city, "ut");
    assert!(h.state().commits.is_empty());
}
