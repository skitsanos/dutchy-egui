use super::super::{Modal, OverlayDismissal, OverlayOptions, render};
use crate::{
    Button, ButtonVariant, Field, Input, ModalWidth, Text, commands::dispatch::ime_active,
};
use egui::{
    Context, Event, Id, IdSalt, InputState, Key, Modifiers, PointerButton, Response, Ui,
    accesskit::Role,
};
use std::borrow::Cow;

pub(super) enum Action {
    Accept,
    Cancel,
    Dismiss(OverlayDismissal),
}

pub(super) struct Preset<'a> {
    id: IdSalt,
    title: Cow<'a, str>,
    message: Cow<'a, str>,
    pub accept: Cow<'a, str>,
    pub cancel: Option<Cow<'a, str>>,
    pub width: ModalWidth,
    pub options: OverlayOptions,
    pub variant: ButtonVariant,
    pub role: Role,
}

impl<'a> Preset<'a> {
    pub fn new(
        id: IdSalt,
        title: Cow<'a, str>,
        message: Cow<'a, str>,
        accept: &'static str,
    ) -> Self {
        Self {
            id,
            title,
            message,
            accept: Cow::Borrowed(accept),
            cancel: None,
            width: ModalWidth::Small,
            options: OverlayOptions::default().dismiss_on_backdrop(false),
            variant: ButtonVariant::Primary,
            role: Role::Dialog,
        }
    }

    pub fn with_cancel(mut self) -> Self {
        self.cancel = Some(Cow::Borrowed("Cancel"));
        self.width = ModalWidth::Medium;
        self
    }

    pub fn show(
        self,
        ctx: &Context,
        open: &mut bool,
        body: impl FnOnce(&mut Ui) -> Entry,
    ) -> Option<Action> {
        let modal = Modal::new(self.id, open, self.title)
            .width(self.width)
            .options(self.options);
        let root = render::root_id(modal.config.id);
        let shown = render::show_with_focus(
            modal.config,
            ctx,
            |ui| {
                let message = ui.add(Text::new(self.message));
                (message.id, body(ui))
            },
            Some(|ui: &mut Ui, (_, entry): &(Id, Entry)| {
                actions(ui, self.cancel, self.accept, self.variant, entry.valid)
            }),
            |(_, entry), buttons| entry.focus.or_else(|| buttons.map(Actions::default_focus)),
        )?;
        let ((message, entry), buttons) = shown.inner;
        ctx.accesskit_node_builder(root, |node| {
            node.set_role(self.role);
            node.set_described_by(vec![message.accesskit_id()]);
        });
        let decision = shown
            .dismissed
            .map(Action::Dismiss)
            .or_else(|| buttons.and_then(|buttons| buttons.decision(entry.submit)));
        if decision.is_some() && *open {
            *open = false;
            ctx.request_repaint();
        }
        decision
    }
}

pub(super) struct Entry {
    focus: Option<Id>,
    valid: bool,
    submit: bool,
}

impl Entry {
    pub fn ready() -> Self {
        Self {
            focus: None,
            valid: true,
            submit: false,
        }
    }

    pub fn editor(
        ui: &mut Ui,
        field: Field<'_>,
        draft: &mut String,
        placeholder: &str,
        valid: impl FnOnce(&str) -> bool,
    ) -> Self {
        let enabled = interactive(ui);
        let previous = ui.memory(|memory| memory.focused());
        let composing = enabled && ime_active(ui.ctx());
        let response = field.show(ui, |ui| {
            ui.add(
                Input::new("dialog-entry", draft)
                    .placeholder(placeholder)
                    .enabled(enabled)
                    .without_return_key(),
            )
        });
        let submit = enabled
            && previous == Some(response.id)
            && response.has_focus()
            && !composing
            && ui.input_mut(|input| {
                let enter = fresh_key(input, Key::Enter);
                input.consume_key(Modifiers::NONE, Key::Enter);
                enter
            });
        Self {
            focus: Some(response.id),
            valid: valid(draft),
            submit,
        }
    }
}

struct Actions {
    cancel: Option<Response>,
    accept: Response,
    active: bool,
}

impl Actions {
    fn default_focus(&self) -> Id {
        self.cancel.as_ref().unwrap_or(&self.accept).id
    }

    fn decision(self, submit: bool) -> Option<Action> {
        if !self.active {
            return None;
        }
        if self.cancel.as_ref().is_some_and(activated) {
            return Some(Action::Cancel);
        }
        (self.accept.enabled() && (submit || activated(&self.accept))).then_some(Action::Accept)
    }
}

fn actions(
    ui: &mut Ui,
    cancel: Option<Cow<'_, str>>,
    accept: Cow<'_, str>,
    variant: ButtonVariant,
    valid: bool,
) -> Actions {
    let active = interactive(ui);
    ui.horizontal_wrapped(|ui| Actions {
        cancel: cancel.map(|label| {
            ui.add(
                Button::new(label)
                    .variant(ButtonVariant::Outline)
                    .enabled(active)
                    .shrink_padding_to_fit(),
            )
        }),
        accept: ui.add(
            Button::new(accept)
                .variant(variant)
                .enabled(active && valid)
                .shrink_padding_to_fit(),
        ),
        active,
    })
    .inner
}

fn interactive(ui: &Ui) -> bool {
    !ui.is_sizing_pass() && ui.memory(|memory| memory.top_modal_layer() == Some(ui.layer_id()))
}

fn activated(response: &Response) -> bool {
    response.enabled()
        && response.clicked()
        && (response.clicked_by(PointerButton::Primary)
            || response.ctx.input(|input| {
                input.has_accesskit_action_request(response.id, egui::accesskit::Action::Click)
                    || fresh_key(input, Key::Enter)
                    || fresh_key(input, Key::Space)
            }))
}

fn fresh_key(input: &InputState, key: Key) -> bool {
    input.events.iter().any(|event| {
        matches!(
            event,
            Event::Key { key: pressed, pressed: true, repeat: false, modifiers, .. }
            if *pressed == key && modifiers.is_none()
        )
    })
}
