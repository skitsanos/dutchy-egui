//! Popover with inner lists, skipped frames, focus return and command keys.

mod common;

use dutchy_egui::{
    Button, Checkbox, Command, CommandRegistry, Popover, PopoverDismissal, SearchState,
    SearchableSelect, Select, SelectOption, Theme,
};
use egui::{Event, Key, KeyboardShortcut, Modifiers, Ui, accesskit::Role};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

struct Host {
    searchable: bool,
    open: bool,
    render: bool,
    move_focus: bool,
    saved: bool,
    choice: Option<u8>,
    search: SearchState,
    registry: CommandRegistry<u8>,
    commands: Vec<u8>,
    dismissals: Vec<PopoverDismissal>,
    changes: usize,
}

impl Default for Host {
    fn default() -> Self {
        Self {
            searchable: false,
            open: false,
            render: true,
            move_focus: false,
            saved: false,
            choice: None,
            search: SearchState::default(),
            registry: CommandRegistry::new(
                "app",
                [Command::new(1, "New").shortcut(KeyboardShortcut::new(Modifiers::NONE, Key::N))],
            ),
            commands: Vec::new(),
            dismissals: Vec::new(),
            changes: 0,
        }
    }
}

impl Host {
    /// The inner list comes last, so it opens below the popover surface.
    fn show(&mut self, ui: &mut Ui) {
        self.commands.extend(
            self.registry
                .dispatch(ui.ctx())
                .into_iter()
                .map(|request| request.value),
        );
        let before = ui.add(Button::new("Before"));
        if !self.render {
            return;
        }
        let options = [
            SelectOption::new(1u8, "Architecture"),
            SelectOption::new(2u8, "Graphic"),
            SelectOption::new(3u8, "Photography"),
            SelectOption::new(4u8, "Typography"),
        ];
        let result = Popover::new("filters", &mut self.open, "Filters").show(
            ui,
            |ui| ui.add(Button::new("Filters")),
            |ui| {
                ui.add(Checkbox::new("saved", &mut self.saved, "Saved only"));
                if ui.add(Button::new("Done")).clicked() {
                    ui.close();
                }
                if self.searchable {
                    SearchableSelect::new("kind", &mut self.choice, &mut self.search, &options)
                        .accessible_name("Kind")
                        .show(ui);
                } else {
                    ui.add(Select::new("kind", &mut self.choice, &options).accessible_name("Kind"));
                }
            },
        );
        self.changes += usize::from(result.trigger.changed());
        if let Some(dismissal) = result.dismissed {
            self.dismissals.push(dismissal);
            if self.move_focus {
                before.request_focus();
            }
        }
    }
}

fn harness(host: Host) -> Harness<'static, Host> {
    Harness::builder()
        .with_size([640.0, 620.0])
        .with_context_setup(|ctx| common::install(ctx, Theme::default().with_reduced_motion(true)))
        .build_ui_state(|ui, host: &mut Host| host.show(ui), host)
}

fn trigger<'a>(h: &'a Harness<'_, Host>) -> egui_kittest::Node<'a> {
    h.get_by_role_and_label(Role::Button, "Filters")
}

fn open_by_pointer(h: &mut Harness<'_, Host>) {
    trigger(h).click();
    h.run_steps(5);
    assert!(h.state().open);
}

fn open_by_keyboard(h: &mut Harness<'_, Host>) {
    trigger(h).focus();
    h.run_steps(2);
    press(h, Key::Enter);
    assert!(h.state().open);
}

fn press(h: &mut Harness<'_, Host>, key: Key) {
    h.key_press(key);
    h.run_steps(5);
}

fn open_list(h: &mut Harness<'_, Host>) {
    if h.state().searchable {
        h.get_by_label("Kind").focus();
        h.run_steps(2);
        press(h, Key::ArrowDown);
    } else {
        h.get_by_label("Kind").click();
        h.run_steps(5);
    }
    assert!(h.query_by_label("Typography").is_some());
}

#[test]
fn escape_closes_an_inner_list_before_the_popover() {
    for searchable in [false, true] {
        let mut h = harness(Host {
            searchable,
            ..Default::default()
        });
        open_by_pointer(&mut h);
        open_list(&mut h);
        press(&mut h, Key::Escape);
        assert!(h.query_by_label("Typography").is_none());
        assert!(h.state().open, "searchable: {searchable}");
        assert!(h.state().dismissals.is_empty());
        press(&mut h, Key::Escape);
        assert!(!h.state().open);
        assert_eq!(h.state().dismissals, [PopoverDismissal::Escape]);
    }
}

#[test]
fn picking_from_an_inner_list_below_the_surface_keeps_the_popover_open() {
    for searchable in [false, true] {
        let mut h = harness(Host {
            searchable,
            ..Default::default()
        });
        open_by_pointer(&mut h);
        let surface = h.get_by_role_and_label(Role::Dialog, "Filters").rect();
        open_list(&mut h);
        let option = h.query_all_by_label("Typography").last().unwrap();
        assert!(option.rect().top() > surface.bottom());
        option.click();
        h.run_steps(5);
        assert_eq!(h.state().choice, Some(4));
        assert!(h.state().open, "searchable: {searchable}");
        assert!(h.state().dismissals.is_empty());

        h.get_by_role_and_label(Role::Button, "Before").click();
        h.run_steps(5);
        assert_eq!(h.state().dismissals, [PopoverDismissal::Outside]);
    }
}

#[test]
fn a_popover_that_was_not_rendered_for_a_frame_closes() {
    let mut h = harness(Host::default());
    open_by_pointer(&mut h);
    h.state_mut().render = false;
    h.run_steps(2);
    assert!(h.state().open);
    h.state_mut().render = true;
    h.run_steps(3);
    assert!(!h.state().open);
    assert_eq!(h.state().dismissals, [PopoverDismissal::AnchorUnavailable]);
}

#[test]
fn opening_focuses_the_trigger_and_each_change_is_reported_once() {
    let mut h = harness(Host::default());
    h.run_steps(2);
    assert!(!trigger(&h).is_focused());
    open_by_pointer(&mut h);
    assert!(trigger(&h).is_focused());
    assert_eq!(h.state().changes, 1);
    let surface = h.get_by_role_and_label(Role::Dialog, "Filters");
    assert_eq!(
        trigger(&h).accesskit_node().data().controls(),
        &[surface.accesskit_node().locate().0],
    );
    press(&mut h, Key::Escape);
    assert_eq!(h.state().changes, 2);
    h.run_steps(3);
    assert_eq!(h.state().changes, 2);
}

#[test]
fn focus_returns_to_the_trigger_after_the_closing_key_is_released() {
    let mut h = harness(Host::default());
    open_by_keyboard(&mut h);
    press(&mut h, Key::Tab);
    press(&mut h, Key::Tab);
    assert!(h.get_by_role_and_label(Role::Button, "Done").is_focused());
    h.key_down(Key::Enter);
    h.run_steps(3);
    assert_eq!(h.state().dismissals, [PopoverDismissal::Content]);
    for _ in 0..3 {
        h.event(Event::Key {
            key: Key::Enter,
            physical_key: Some(Key::Enter),
            pressed: true,
            repeat: true,
            modifiers: Modifiers::NONE,
        });
        h.run_steps(2);
    }
    assert!(!h.state().open);
    assert!(!trigger(&h).is_focused());
    h.key_up(Key::Enter);
    h.run_steps(3);
    assert!(trigger(&h).is_focused());
    assert!(!h.state().open);
}

#[test]
fn a_host_focus_move_on_dismissal_is_kept() {
    let mut h = harness(Host {
        move_focus: true,
        ..Default::default()
    });
    open_by_keyboard(&mut h);
    press(&mut h, Key::Tab);
    press(&mut h, Key::Tab);
    assert!(h.get_by_role_and_label(Role::Button, "Done").is_focused());
    // Focus return waits for the release. The host moves focus meanwhile.
    h.key_down(Key::Enter);
    h.run_steps(3);
    assert!(!h.state().open);
    assert!(h.get_by_role_and_label(Role::Button, "Before").is_focused());
    h.key_up(Key::Enter);
    h.run_steps(3);
    assert!(h.get_by_role_and_label(Role::Button, "Before").is_focused());
}

#[test]
fn application_shortcuts_wait_while_the_popover_is_open() {
    let mut h = harness(Host::default());
    h.run_steps(2);
    press(&mut h, Key::N);
    assert_eq!(h.state().commands, [1]);
    open_by_pointer(&mut h);
    press(&mut h, Key::N);
    assert_eq!(h.state().commands, [1]);
    press(&mut h, Key::Escape);
    press(&mut h, Key::N);
    assert_eq!(h.state().commands, [1, 1]);
}
