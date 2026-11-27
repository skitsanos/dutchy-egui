//! Preset outcomes, native focus, destructive gates, and constrained layout.

mod common;

use dutchy_egui::{
    Accent, AlertDialog, AlertResult, ConfirmDialog, ConfirmResult, Mode, OverlayDismissal,
    OverlayOptions, PromptDialog, PromptResult, Theme,
};
use egui::{
    Event, ImeEvent, Key, Modifiers, Rect,
    accesskit::{Action, ActionRequest, Role},
};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

#[derive(Clone, Copy)]
enum Kind {
    Confirm,
    CheckedConfirm,
    Alert,
    Prompt,
}

#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Confirm(ConfirmResult),
    Alert(AlertResult),
    Prompt(PromptResult),
}

struct Host {
    kind: Kind,
    open: bool,
    outer_active: bool,
    outcomes: Vec<Outcome>,
    draft: String,
    phrase: &'static str,
    backdrop: bool,
    cover: bool,
}

impl Host {
    fn new(kind: Kind) -> Self {
        Self {
            kind,
            open: false,
            outer_active: false,
            outcomes: Vec::new(),
            draft: String::new(),
            phrase: "ARCHIVE",
            backdrop: false,
            cover: false,
        }
    }

    fn show(&mut self, ui: &mut egui::Ui) {
        let opener = ui.button("Open preset");
        if opener.clicked() {
            self.open = true;
        }
        ui.allocate_space([0.0, 38.0].into());
        if ui.button("Outside action").clicked() {
            self.outer_active = true;
        }
        let options = OverlayOptions::default()
            .dismiss_on_backdrop(self.backdrop)
            .return_focus(opener.id);
        let result = match self.kind {
            Kind::Confirm | Kind::CheckedConfirm => {
                let confirm = ConfirmDialog::new(
                    "preset",
                    &mut self.open,
                    "Archive project?",
                    "Save a copy before archiving this project.",
                )
                .cancel_label("Keep project")
                .confirm_label("Archive project")
                .options(options)
                .destructive(true);
                let confirm = if matches!(self.kind, Kind::CheckedConfirm) {
                    confirm.require_text(&mut self.draft, self.phrase)
                } else {
                    confirm
                };
                confirm.show(ui.ctx()).map(Outcome::Confirm)
            }
            Kind::Alert => AlertDialog::new(
                "preset",
                &mut self.open,
                "Export complete",
                "The file is ready.",
            )
            .acknowledge_label("Got it")
            .options(options)
            .show(ui.ctx())
            .map(Outcome::Alert),
            Kind::Prompt => PromptDialog::new(
                "preset",
                &mut self.open,
                "Rename project",
                "Enter a project name.",
                &mut self.draft,
            )
            .label("Project name")
            .submit_label("Save name")
            .required(true)
            .options(options)
            .show(ui.ctx())
            .map(Outcome::Prompt),
        };
        self.outcomes.extend(result);

        dutchy_egui::Modal::new("cover", &mut self.cover, "Covering dialog")
            .show(ui.ctx(), |ui| ui.label("Other modal content"));
    }
}

fn harness(kind: Kind, size: [f32; 2], mode: Mode, scale: f32) -> Harness<'static, Host> {
    Harness::builder()
        .with_size(size)
        .with_pixels_per_point(scale)
        .with_context_setup(move |ctx| {
            common::install(
                ctx,
                Theme::new(Accent::Orange, mode).with_reduced_motion(true),
            );
        })
        .build_ui_state(|ui, host: &mut Host| host.show(ui), Host::new(kind))
}

fn open(h: &mut Harness<'_, Host>) {
    h.get_by_label("Open preset").focus();
    h.run_steps(2);
    press(h, Key::Enter);
    assert!(h.state().open);
    assert!(h.state().outcomes.is_empty());
}

fn press(h: &mut Harness<'_, Host>, key: Key) {
    h.key_press(key);
    h.run_steps(5);
}

fn assert_returned(h: &Harness<'_, Host>, result: Outcome) {
    assert!(!h.state().open);
    assert_eq!(h.state().outcomes, [result]);
    assert!(h.get_by_label("Open preset").is_focused());
    assert!(!h.state().outer_active);
}

#[test]
fn confirmation_starts_on_cancel_and_fresh_enter_or_click_reports_one_result() {
    let mut h = harness(Kind::Confirm, [800.0, 560.0], Mode::Light, 1.0);
    h.get_by_label("Open preset").focus();
    h.run_steps(2);
    h.event(enter(false));
    h.run_steps(5);
    assert!(h.get_by_label("Keep project").is_focused());
    h.event(enter(true));
    h.run_steps(3);
    assert!(h.state().open);
    assert!(h.state().outcomes.is_empty());
    h.key_up(Key::Enter);
    h.run_steps(2);

    press(&mut h, Key::Enter);
    assert_returned(&h, Outcome::Confirm(ConfirmResult::Cancelled));
    h.state_mut().outcomes.clear();
    open(&mut h);
    h.get_by_label("Archive project").click();
    h.run_steps(5);
    assert_returned(&h, Outcome::Confirm(ConfirmResult::Confirmed));
    h.run_steps(3);
    assert_eq!(h.state().outcomes.len(), 1);
}

#[test]
fn typed_confirmation_requires_an_exact_nonempty_phrase_for_keyboard_and_assistive_actions() {
    let mut h = harness(Kind::CheckedConfirm, [800.0, 560.0], Mode::Dark, 2.0);
    open(&mut h);
    assert!(h.get_by_label("Confirmation text").is_focused());

    for invalid in ["", "archive", "ARCHIVE "] {
        h.state_mut().draft = invalid.into();
        h.run_steps(2);
        let action = h.get_by_role_and_label(Role::Button, "Archive project");
        assert!(action.accesskit_node().is_disabled());
        let (target_node, target_tree) = action.accesskit_node().locate();
        h.event(Event::AccessKitActionRequest(ActionRequest {
            action: Action::Click,
            target_node,
            target_tree,
            data: None,
        }));
        press(&mut h, Key::Enter);
        assert!(h.state().open);
        assert!(h.state().outcomes.is_empty());
    }

    h.state_mut().phrase = "";
    h.state_mut().draft.clear();
    h.run_steps(2);
    press(&mut h, Key::Enter);
    assert!(h.state().open);
    assert!(h.state().outcomes.is_empty());

    h.state_mut().phrase = "ARCHIVE";
    h.input_mut().events = vec![Event::Text("ARCHIVE".into()), enter(false)];
    h.run_steps(5);
    // Focus returns to the opener once the key is released.
    h.key_up(Key::Enter);
    h.run_steps(3);
    assert_returned(&h, Outcome::Confirm(ConfirmResult::Confirmed));
}

#[test]
fn alert_uses_alert_dialog_semantics_and_distinguishes_acknowledgment_from_dismissal() {
    let mut h = harness(Kind::Alert, [800.0, 560.0], Mode::Light, 1.0);
    open(&mut h);
    let dialog = h.get_by_role_and_label(Role::AlertDialog, "Export complete");
    let message = h.get_by_label("The file is ready.");
    assert!(dialog.accesskit_node().data().is_modal());
    assert_eq!(
        dialog.accesskit_node().data().described_by(),
        &[message.accesskit_node().locate().0],
    );
    assert!(h.get_by_label("Got it").is_focused());
    h.get_by_label("Outside action").click();
    h.run_steps(3);
    assert!(h.state().open);
    press(&mut h, Key::Escape);
    assert_returned(
        &h,
        Outcome::Alert(AlertResult::Dismissed(OverlayDismissal::Escape)),
    );

    h.state_mut().outcomes.clear();
    open(&mut h);
    press(&mut h, Key::Enter);
    assert_returned(&h, Outcome::Alert(AlertResult::Acknowledged));

    h.state_mut().outcomes.clear();
    open(&mut h);
    h.get_by_label("Close Export complete").click();
    h.run_steps(5);
    assert_returned(
        &h,
        Outcome::Alert(AlertResult::Dismissed(OverlayDismissal::CloseButton)),
    );
}

#[test]
fn prompt_preserves_the_draft_through_cancel_and_dismissal_and_submits_exact_text() {
    let mut h = harness(Kind::Prompt, [800.0, 560.0], Mode::Light, 1.0);
    open(&mut h);
    let input = h.get_by_role_and_label(Role::TextInput, "Project name");
    assert!(input.is_focused());
    assert!(input.accesskit_node().data().is_required());
    h.event(Event::Text("   ".into()));
    press(&mut h, Key::Enter);
    assert!(h.state().open);
    assert!(h.state().outcomes.is_empty());

    h.get_by_label("Project name").type_text("Canal ");
    h.run_steps(2);
    let draft = h.state().draft.clone();
    assert_eq!(draft, "   Canal ");
    h.get_by_label("Cancel").click();
    h.run_steps(5);
    assert_returned(&h, Outcome::Prompt(PromptResult::Cancelled));
    assert_eq!(h.state().draft, draft);

    h.state_mut().outcomes.clear();
    open(&mut h);
    press(&mut h, Key::Escape);
    assert_returned(
        &h,
        Outcome::Prompt(PromptResult::Dismissed(OverlayDismissal::Escape)),
    );
    assert_eq!(h.state().draft, draft);

    h.state_mut().outcomes.clear();
    open(&mut h);
    h.key_press_modifiers(Modifiers::COMMAND, Key::Enter);
    h.run_steps(3);
    assert!(h.state().open);
    press(&mut h, Key::Enter);
    assert_returned(&h, Outcome::Prompt(PromptResult::Submitted(draft.clone())));
    assert_eq!(h.state().draft, draft);
}

#[test]
fn ime_confirmation_keeps_the_prompt_open_until_the_next_enter() {
    let mut h = harness(Kind::Prompt, [800.0, 560.0], Mode::Light, 1.0);
    open(&mut h);
    h.event(Event::Ime(ImeEvent::Preedit {
        text: "é".into(),
        active_range_chars: None,
    }));
    h.run_steps(2);
    h.input_mut().events = vec![Event::Ime(ImeEvent::Commit("é".into())), enter(false)];
    h.run_steps(3);
    assert_eq!(h.state().draft, "é");
    assert!(h.state().open);
    assert!(h.state().outcomes.is_empty());
    h.key_up(Key::Enter);
    h.run_steps(2);
    press(&mut h, Key::Enter);
    assert_returned(&h, Outcome::Prompt(PromptResult::Submitted("é".into())));
}

#[test]
fn an_opt_in_backdrop_dismisses_without_activating_the_content_below() {
    let mut h = harness(Kind::Prompt, [800.0, 560.0], Mode::Light, 1.0);
    h.state_mut().backdrop = true;
    h.state_mut().draft = "Draft".into();
    open(&mut h);
    h.get_by_label("Outside action").click();
    h.run_steps(5);
    assert_returned(
        &h,
        Outcome::Prompt(PromptResult::Dismissed(OverlayDismissal::Backdrop)),
    );
    assert_eq!(h.state().draft, "Draft");
}

#[test]
fn only_the_topmost_preset_can_submit() {
    let mut h = harness(Kind::Prompt, [800.0, 560.0], Mode::Light, 1.0);
    h.state_mut().draft = "Draft".into();
    open(&mut h);
    h.state_mut().cover = true;
    h.run_steps(5);
    let accept = h.get_by_role_and_label(Role::Button, "Save name");
    assert!(accept.accesskit_node().is_disabled());
    let (target_node, target_tree) = accept.accesskit_node().locate();
    h.event(Event::AccessKitActionRequest(ActionRequest {
        action: Action::Click,
        target_node,
        target_tree,
        data: None,
    }));
    h.event(Event::Text("Background edit".into()));
    h.run_steps(3);
    assert!(h.state().open);
    assert_eq!(h.state().draft, "Draft");
    assert!(h.state().outcomes.is_empty());
    press(&mut h, Key::Escape);
    assert!(!h.state().cover);
    press(&mut h, Key::Enter);
    assert_returned(&h, Outcome::Prompt(PromptResult::Submitted("Draft".into())));
}

#[test]
fn preset_actions_share_a_row_on_desktop_and_wrap_on_narrow_windows() {
    for (mode, scale) in [(Mode::Light, 1.0), (Mode::Dark, 2.0)] {
        let mut h = harness(Kind::Confirm, [800.0, 560.0], mode, scale);
        open(&mut h);
        let rects = |h: &Harness<'_, Host>| -> (Rect, Rect, Rect) {
            (
                h.get_by_role_and_label(Role::Dialog, "Archive project?")
                    .rect(),
                h.get_by_label("Keep project").rect(),
                h.get_by_label("Archive project").rect(),
            )
        };
        let (dialog, cancel, accept) = rects(&h);
        assert_eq!(
            cancel.top(),
            accept.top(),
            "{dialog:?} {cancel:?} {accept:?}"
        );
        assert!(dialog.contains_rect(cancel.union(accept)));
        h.set_size([320.0, 560.0].into());
        h.run_steps(5);
        let (dialog, cancel, accept) = rects(&h);
        assert!(accept.top() > cancel.bottom());
        assert!(dialog.contains_rect(cancel.union(accept)));
        h.check_accessibility();
    }
}

fn enter(repeat: bool) -> Event {
    Event::Key {
        key: Key::Enter,
        physical_key: Some(Key::Enter),
        pressed: true,
        repeat,
        modifiers: Modifiers::NONE,
    }
}
