//! Lists, menus and popups opened from Popover content, with and without a Modal.

mod common;

use dutchy_egui::calendar::Date;
use dutchy_egui::{
    Button, Combobox, DatePicker, Dropdown, Menu, MenuItem, Modal, MultiSelect, Popover,
    PopoverDismissal, SearchState, Select, SelectOption, Theme,
};
use egui::{Key, Popup, Ui, accesskit::Role};
use egui_kittest::{Harness, kittest::Queryable};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Child {
    Combobox,
    MultiSelect,
    DatePicker,
    Dropdown,
    /// An inline menu whose submenu opens on hover and ignores Escape.
    Submenu,
    /// A Select beside an egui popup that the host never closes.
    Pinned,
    /// A host popup that consumes Escape to clear its query and stays open.
    Clearing,
}

const LISTS: [Child; 4] = [
    Child::Combobox,
    Child::MultiSelect,
    Child::DatePicker,
    Child::Dropdown,
];

struct Host {
    child: Child,
    modal: Option<bool>,
    open: bool,
    menu_open: bool,
    city: String,
    query: String,
    media: Vec<u8>,
    search: SearchState,
    date: Option<Date>,
    kind: Option<u8>,
    actions: Vec<u8>,
    dismissals: Vec<PopoverDismissal>,
}

impl Host {
    fn new(child: Child, modal: bool) -> Self {
        Self {
            child,
            modal: modal.then_some(true),
            open: false,
            menu_open: false,
            city: String::new(),
            query: "ab".into(),
            media: Vec::new(),
            search: SearchState::default(),
            date: Date::new(2026, 11, 7),
            kind: None,
            actions: Vec::new(),
            dismissals: Vec::new(),
        }
    }

    fn show(&mut self, ui: &mut Ui) {
        if let Some(mut open) = self.modal {
            Modal::new("setup", &mut open, "Setup").show(ui.ctx(), |ui| self.panel(ui));
            self.modal = Some(open);
        } else {
            self.panel(ui);
        }
    }

    fn panel(&mut self, ui: &mut Ui) {
        let mut open = self.open;
        let result = Popover::new("filters", &mut open, "Filters")
            .width(260.0)
            .show(
                ui,
                |ui| ui.add(Button::new("Filters")),
                |ui| self.content(ui),
            );
        self.open = open;
        self.dismissals.extend(result.dismissed);
    }

    fn content(&mut self, ui: &mut Ui) {
        match self.child {
            Child::Combobox => {
                let cities = ["Amsterdam", "Antwerp", "Arnhem", "Athens"];
                Combobox::new("city", &mut self.city, &cities[..])
                    .accessible_name("City")
                    .show(ui);
            }
            Child::MultiSelect => self.media(ui),
            Child::DatePicker => {
                let today = Date::new(2026, 11, 7).unwrap();
                ui.add(
                    DatePicker::new("issued", &mut self.date)
                        .accessible_name("Date of issue")
                        .today(today),
                );
            }
            Child::Dropdown => {
                let items = [MenuItem::new(1u8, "Edit"), MenuItem::new(2u8, "Archive")];
                let result = Dropdown::new("actions", &mut self.menu_open, &items)
                    .accessible_name("Actions")
                    .show(ui, |ui| ui.add(Button::new("Actions")));
                self.actions.extend(result.action);
            }
            Child::Submenu => {
                let formats = [MenuItem::new(2u8, "PNG"), MenuItem::new(3u8, "SVG")];
                let items = [MenuItem::new(1u8, "Export").submenu(&formats)];
                let _ = Menu::new("inline", &items).show(ui);
            }
            Child::Clearing => {
                let anchor = ui.add(Button::new("Anchor"));
                Popup::from_response(&anchor).open(true).show(|ui| {
                    let escape = |input: &mut egui::InputState| {
                        input.consume_key(egui::Modifiers::NONE, Key::Escape)
                    };
                    if !self.query.is_empty() && ui.input_mut(escape) {
                        self.query.clear();
                    }
                    ui.label("Results");
                });
            }
            Child::Pinned => {
                let kinds = [
                    SelectOption::new(1u8, "Graphic"),
                    SelectOption::new(2u8, "Typography"),
                ];
                ui.add(Select::new("kind", &mut self.kind, &kinds).accessible_name("Kind"));
                let anchor = ui.add(Button::new("Anchor"));
                Popup::from_response(&anchor)
                    .open(true)
                    .show(|ui| ui.label("Pinned hint"));
            }
        }
    }

    fn media(&mut self, ui: &mut Ui) {
        let options = [
            SelectOption::new(1u8, "Photography").id_salt(1),
            SelectOption::new(2u8, "Posters").id_salt(2),
        ];
        let result = MultiSelect::new("media", &self.media, &mut self.search, &options)
            .accessible_name("Media")
            .show(ui);
        for request in result.requests {
            self.media.retain(|value| *value != request.value);
            if request.selected {
                self.media.push(request.value);
            }
        }
    }

    fn picked(&self) -> bool {
        match self.child {
            Child::Combobox => self.city == "Athens",
            Child::MultiSelect => self.media == [2],
            Child::DatePicker => self.date == Date::new(2026, 11, 28),
            Child::Dropdown => self.actions == [2],
            Child::Submenu | Child::Pinned | Child::Clearing => false,
        }
    }
}

fn harness(child: Child, modal: bool) -> Harness<'static, Host> {
    let mut h = Harness::builder()
        .with_size([900.0, 760.0])
        .with_context_setup(|ctx| common::install(ctx, Theme::default().with_reduced_motion(true)))
        .build_ui_state(|ui, host: &mut Host| host.show(ui), Host::new(child, modal));
    h.run_steps(3);
    h.get_by_role_and_label(Role::Button, "Filters").click();
    h.run_steps(5);
    assert!(h.state().open);
    h
}

fn press(h: &mut Harness<'_, Host>, key: Key) {
    h.key_press(key);
    h.run_steps(5);
}

fn escape_in_one_frame(h: &mut Harness<'_, Host>) {
    for pressed in [true, false] {
        h.input_mut().events.push(egui::Event::Key {
            key: Key::Escape,
            physical_key: Some(Key::Escape),
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.step();
}

/// Open the child surface and return the role and label of an entry on it.
fn open_child(h: &mut Harness<'_, Host>) -> (Role, &'static str) {
    let entry = match h.state().child {
        Child::Combobox => {
            h.get_by_label("City").focus();
            (Role::ListBoxOption, "Athens")
        }
        Child::MultiSelect => {
            h.get_by_role_and_label(Role::EditableComboBox, "Media")
                .focus();
            (Role::ListBoxOption, "Posters")
        }
        Child::DatePicker => {
            h.get_by_role_and_label(Role::Button, "Choose Date of issue")
                .click();
            (Role::Button, "28 November 2026")
        }
        Child::Dropdown => {
            h.get_by_role_and_label(Role::Button, "Actions").click();
            (Role::MenuItem, "Archive")
        }
        Child::Submenu => {
            let row = h.get_by_role_and_label(Role::MenuItem, "Export").rect();
            h.hover_at(row.center());
            (Role::MenuItem, "SVG")
        }
        Child::Clearing => unreachable!(),
        Child::Pinned => {
            h.get_by_label("Kind").click();
            (Role::Unknown, "Typography")
        }
    };
    h.run_steps(5);
    if matches!(entry.0, Role::ListBoxOption) {
        press(h, Key::ArrowDown);
    }
    assert!(shown(h, entry), "{:?}", h.state().child);
    entry
}

fn shown(h: &Harness<'_, Host>, (role, label): (Role, &str)) -> bool {
    if role == Role::Unknown {
        h.query_all_by_label(label).count() > 0
    } else {
        h.query_all_by_role_and_label(role, label).count() > 0
    }
}

#[test]
fn a_choice_from_a_child_list_keeps_the_popover_open() {
    for child in LISTS {
        for modal in [false, true] {
            let mut h = harness(child, modal);
            let (role, label) = open_child(&mut h);
            h.query_all_by_role_and_label(role, label)
                .last()
                .unwrap()
                .click();
            h.run_steps(5);
            let state = h.state();
            assert!(state.picked(), "{child:?}, modal: {modal}");
            assert!(state.open, "{child:?}, modal: {modal}");
            assert!(state.dismissals.is_empty());
            assert_eq!(state.modal, modal.then_some(true));
        }
    }
}

#[test]
fn escape_closes_a_child_list_then_the_popover_then_the_modal() {
    for child in LISTS {
        for modal in [false, true] {
            let mut h = harness(child, modal);
            let entry = open_child(&mut h);
            press(&mut h, Key::Escape);
            assert!(!shown(&h, entry), "{child:?}, modal: {modal}");
            assert!(h.state().open, "{child:?}, modal: {modal}");
            assert!(h.state().dismissals.is_empty());

            press(&mut h, Key::Escape);
            assert!(!h.state().open);
            assert_eq!(h.state().dismissals, [PopoverDismissal::Escape]);
            assert_eq!(h.state().modal, modal.then_some(true));

            press(&mut h, Key::Escape);
            assert_eq!(h.state().modal, modal.then_some(false));
        }
    }
}

#[test]
fn a_child_popup_that_stays_open_does_not_hold_escape() {
    for child in [Child::Submenu, Child::Pinned] {
        for modal in [false, true] {
            let mut h = harness(child, modal);
            if child == Child::Submenu {
                open_child(&mut h);
            }
            press(&mut h, Key::Escape);
            assert!(!h.state().open, "{child:?}, modal: {modal}");
            assert_eq!(h.state().dismissals, [PopoverDismissal::Escape]);
            assert_eq!(h.state().modal, modal.then_some(true));

            press(&mut h, Key::Escape);
            assert_eq!(h.state().modal, modal.then_some(false));
        }
    }
}

#[test]
fn escape_on_the_follow_up_frame_reaches_the_modal() {
    let mut h = harness(Child::Pinned, true);
    assert!(h.query_by_label("Pinned hint").is_some());
    escape_in_one_frame(&mut h);
    assert!(h.state().open);
    assert!(h.state().dismissals.is_empty());
    assert_eq!(h.state().modal, Some(true));

    escape_in_one_frame(&mut h);
    assert!(!h.state().open);
    assert_eq!(h.state().dismissals, [PopoverDismissal::Escape]);
    assert_eq!(h.state().modal, Some(false));
}

#[test]
fn escape_on_the_follow_up_frame_goes_to_a_remaining_child_after_a_list_closes() {
    let mut h = harness(Child::Pinned, true);
    let entry = open_child(&mut h);
    escape_in_one_frame(&mut h);
    assert!(h.state().open);
    assert_eq!(h.state().modal, Some(true));

    escape_in_one_frame(&mut h);
    assert!(!shown(&h, entry));
    assert!(h.state().open, "the remaining popup gets the second press");
    assert_eq!(h.state().modal, Some(true));

    h.step();
    assert!(!h.state().open);
    assert_eq!(h.state().dismissals, [PopoverDismissal::Escape]);
    assert_eq!(h.state().modal, Some(true));
}

#[test]
fn a_list_that_closes_takes_escape_beside_a_popup_that_stays() {
    let mut h = harness(Child::Pinned, false);
    let entry = open_child(&mut h);
    press(&mut h, Key::Escape);
    assert!(!shown(&h, entry));
    assert!(h.state().open);
    assert!(h.state().dismissals.is_empty());

    press(&mut h, Key::Escape);
    assert!(!h.state().open);
    assert_eq!(h.state().dismissals, [PopoverDismissal::Escape]);
}

#[test]
fn a_child_popup_that_consumes_escape_keeps_the_popover_open() {
    let mut h = harness(Child::Clearing, false);
    press(&mut h, Key::Escape);
    assert!(h.state().query.is_empty());
    assert!(h.state().open);
    assert!(h.state().dismissals.is_empty());

    press(&mut h, Key::Escape);
    assert!(!h.state().open);
    assert_eq!(h.state().dismissals, [PopoverDismissal::Escape]);
}
