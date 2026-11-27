//! Preset defaults, held keys and the wording of the exact-text check.

mod common;

use dutchy_egui::{
    Accent, AlertDialog, AlertResult, ConfirmDialog, Mode, OverlayOptions, PromptDialog, Theme,
};
use egui::{Event, Id, Key, Modifiers, accesskit::Role};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

#[derive(Default)]
struct Host {
    prompt: bool,
    checked: bool,
    reworded: bool,
    open: bool,
    draft: String,
    outside: bool,
    outcomes: Vec<String>,
}

impl Host {
    /// Presets keep their own options: nothing here calls `.options(...)`.
    fn show(&mut self, ui: &mut egui::Ui) {
        if ui.button("Open preset").clicked() {
            self.open = true;
        }
        ui.allocate_space([0.0, 38.0].into());
        if ui.button("Outside action").clicked() {
            self.outside = true;
        }
        let outcome = if self.prompt {
            PromptDialog::new(
                "preset",
                &mut self.open,
                "Rename project",
                "Enter a project name.",
                &mut self.draft,
            )
            .label("Project name")
            .show(ui.ctx())
            .map(|result| format!("{result:?}"))
        } else {
            let mut dialog = ConfirmDialog::new(
                "preset",
                &mut self.open,
                "Archive project?",
                "Save a copy first.",
            );
            if self.checked {
                dialog = dialog.require_text(&mut self.draft, "ARCHIVE");
            }
            if self.reworded {
                dialog = dialog
                    .confirmation_label("Project code")
                    .confirmation_help("Enter the project code to archive it.");
            }
            dialog.show(ui.ctx()).map(|result| format!("{result:?}"))
        };
        self.outcomes.extend(outcome);
    }
}

fn harness(host: Host) -> Harness<'static, Host> {
    Harness::builder()
        .with_size([800.0, 560.0])
        .with_context_setup(|ctx| {
            common::install(ctx, Theme::default().with_reduced_motion(true));
        })
        .build_ui_state(|ui, host: &mut Host| host.show(ui), host)
}

fn open(h: &mut Harness<'_, Host>) {
    h.get_by_label("Open preset").focus();
    h.run_steps(2);
    h.key_press(Key::Enter);
    h.run_steps(5);
    assert!(h.state().open);
}

fn key(key: Key, repeat: bool) -> Event {
    Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn a_held_enter_answers_once_and_focus_returns_on_release() {
    for prompt in [false, true] {
        let mut h = harness(Host {
            prompt,
            ..Default::default()
        });
        open(&mut h);
        h.key_down(Key::Enter);
        h.run_steps(5);
        assert!(!h.state().open);
        assert_eq!(h.state().outcomes.len(), 1);

        for _ in 0..3 {
            h.event(key(Key::Enter, true));
            h.run_steps(3);
        }
        assert!(!h.state().open, "a key repeat reopened the dialog");
        assert_eq!(h.state().outcomes.len(), 1);
        assert!(!h.get_by_label("Open preset").is_focused());

        h.key_up(Key::Enter);
        h.run_steps(3);
        assert!(h.get_by_label("Open preset").is_focused());
        assert!(!h.state().open);
    }
}

#[derive(Default)]
struct LateOpener {
    open: bool,
    opener: Option<Id>,
    opens: usize,
    outcomes: Vec<AlertResult>,
}

#[test]
fn an_enter_repeat_batched_with_release_cannot_reopen_the_dialog() {
    repeat_with_release(Key::Enter, Mode::Light, 1.0);
}

#[test]
fn a_space_repeat_batched_with_release_cannot_reopen_the_dialog() {
    repeat_with_release(Key::Space, Mode::Dark, 2.0);
}

fn repeat_with_release(activation: Key, mode: Mode, scale: f32) {
    let mut h = Harness::builder()
        .with_size([800.0, 560.0])
        .with_pixels_per_point(scale)
        .with_context_setup(move |ctx| {
            common::install(
                ctx,
                Theme::new(Accent::Orange, mode).with_reduced_motion(true),
            );
        })
        .build_ui_state(
            |ui, host: &mut LateOpener| {
                let options = OverlayOptions::default().return_focus(host.opener);
                let result =
                    AlertDialog::new("alert", &mut host.open, "Notice", "Export complete.")
                        .options(options)
                        .show(ui.ctx());
                host.outcomes.extend(result);

                // The opener reads key events after the dialog can restore its focus.
                let opener = ui.button("Open alert");
                host.opener = Some(opener.id);
                if opener.clicked() {
                    host.open = true;
                    host.opens += 1;
                }
            },
            LateOpener::default(),
        );
    h.get_by_label("Open alert").focus();
    h.run_steps(2);
    h.key_press(Key::Enter);
    h.run_steps(5);
    assert_eq!(h.state().opens, 1);
    assert!(h.get_by_label("OK").is_focused());

    h.key_down(activation);
    h.run_steps(4);
    assert!(!h.state().open);
    assert_eq!(h.state().outcomes, [AlertResult::Acknowledged]);
    assert!(!h.get_by_label("Open alert").is_focused());

    h.input_mut().events = vec![
        key(activation, true),
        Event::Key {
            key: activation,
            physical_key: Some(activation),
            pressed: false,
            repeat: false,
            modifiers: Modifiers::NONE,
        },
    ];
    h.run_steps(5);
    assert!(
        !h.state().open,
        "{activation:?} repeat reopened the alert in its release frame",
    );
    assert_eq!(h.state().opens, 1);
    assert_eq!(h.state().outcomes, [AlertResult::Acknowledged]);
    assert!(h.get_by_label("Open alert").is_focused());
}

#[test]
fn the_backdrop_does_not_dismiss_a_preset_by_default() {
    let mut h = harness(Host::default());
    open(&mut h);
    h.get_by_label("Outside action").click();
    h.run_steps(5);
    assert!(h.state().open);
    assert!(h.state().outcomes.is_empty());
    assert!(!h.state().outside);
}

#[test]
fn enter_arriving_with_the_focus_change_does_not_submit() {
    let mut h = harness(Host {
        prompt: true,
        draft: "Canal".into(),
        ..Default::default()
    });
    open(&mut h);
    h.get_by_label("Close Rename project").focus();
    h.run_steps(2);
    h.input_mut().events = vec![key(Key::Tab, false), key(Key::Enter, false)];
    h.run_steps(3);
    assert!(
        h.get_by_role_and_label(Role::TextInput, "Project name")
            .is_focused()
    );
    assert!(h.state().open);
    assert!(h.state().outcomes.is_empty());
}

#[test]
fn the_exact_text_check_names_its_phrase_and_accepts_host_wording() {
    let mut h = harness(Host {
        checked: true,
        ..Default::default()
    });
    open(&mut h);
    let editor = h.get_by_role_and_label(Role::TextInput, "Confirmation text");
    assert!(editor.is_focused());
    assert_eq!(
        editor.accesskit_node().data().description(),
        Some("Type “ARCHIVE” exactly."),
    );

    let mut h = harness(Host {
        checked: true,
        reworded: true,
        ..Default::default()
    });
    open(&mut h);
    let editor = h.get_by_role_and_label(Role::TextInput, "Project code");
    assert!(editor.is_focused());
    assert_eq!(
        editor.accesskit_node().data().description(),
        Some("Enter the project code to archive it."),
    );
    assert!(h.query_by_label("Confirmation text").is_none());
}
