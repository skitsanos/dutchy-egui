mod surface;

use super::{OverlayDismissal, OverlayOptions};
use crate::{ButtonVariant, Field, ModalWidth};
use egui::{Context, IdSalt};
use std::borrow::Cow;
use surface::{Action, Entry, Preset};

/// Outcome of a confirmation dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConfirmResult {
    /// The user activated the confirm action.
    Confirmed,
    /// The user activated the Cancel action.
    Cancelled,
    /// The modal was dismissed through its close policy.
    Dismissed(OverlayDismissal),
}

/// Outcome of an acknowledgment dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AlertResult {
    /// The user activated the acknowledgment action.
    Acknowledged,
    /// The modal was dismissed through its close policy.
    Dismissed(OverlayDismissal),
}

/// Outcome of a prompt dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PromptResult {
    /// The text as submitted, including any leading or trailing whitespace.
    Submitted(String),
    /// The user activated the Cancel action.
    Cancelled,
    /// The modal was dismissed through its close policy.
    Dismissed(OverlayDismissal),
}

/// A modal confirmation with an optional exact-text check.
#[must_use = "Call show to render the confirmation"]
pub struct ConfirmDialog<'a> {
    preset: Preset<'a>,
    open: &'a mut bool,
    challenge: Option<Challenge<'a>>,
    challenge_label: Cow<'a, str>,
    challenge_help: Option<Cow<'a, str>>,
}

struct Challenge<'a> {
    draft: &'a mut String,
    phrase: Cow<'a, str>,
}

impl<'a> ConfirmDialog<'a> {
    /// Bind a stable modal ID, host-owned visibility, title and message.
    pub fn new(
        id: impl egui::AsIdSalt,
        open: &'a mut bool,
        title: impl Into<Cow<'a, str>>,
        message: impl Into<Cow<'a, str>>,
    ) -> Self {
        Self {
            preset: Preset::new(IdSalt::new(id), title.into(), message.into(), "Confirm")
                .with_cancel(),
            open,
            challenge: None,
            challenge_label: Cow::Borrowed("Confirmation text"),
            challenge_help: None,
        }
    }

    /// Set the affirmative action's label.
    pub fn confirm_label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.preset.accept = label.into();
        self
    }

    /// Set the Cancel action's label.
    pub fn cancel_label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.preset.cancel = Some(label.into());
        self
    }

    /// Use the destructive button treatment for the affirmative action.
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.preset.variant = if destructive {
            ButtonVariant::Destructive
        } else {
            ButtonVariant::Primary
        };
        self
    }

    /// Allow confirmation only when the draft exactly matches a nonempty phrase.
    /// Clear the host-owned draft when opening a new confirmation.
    pub fn require_text(mut self, draft: &'a mut String, phrase: impl Into<Cow<'a, str>>) -> Self {
        self.challenge = Some(Challenge {
            draft,
            phrase: phrase.into(),
        });
        self
    }

    /// Label of the `require_text` editor. Defaults to "Confirmation text".
    pub fn confirmation_label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.challenge_label = label.into();
        self
    }

    /// Help under the `require_text` editor, replacing the line that names
    /// the phrase. Tell the user what to type.
    pub fn confirmation_help(mut self, help: impl Into<Cow<'a, str>>) -> Self {
        self.challenge_help = Some(help.into());
        self
    }

    /// Set the preferred width, constrained by the viewport.
    pub fn width(mut self, width: ModalWidth) -> Self {
        self.preset.width = width;
        self
    }

    /// Set Modal dismissal and focus options.
    pub fn options(mut self, options: OverlayOptions) -> Self {
        self.preset.options = options;
        self
    }

    /// Render every frame, including while closed, for focus restoration.
    /// A result closes the modal and can be handled by the host that frame.
    pub fn show(self, ctx: &Context) -> Option<ConfirmResult> {
        let action = self.preset.show(ctx, self.open, |ui| {
            let Some(challenge) = self.challenge else {
                return Entry::ready();
            };
            let help = self
                .challenge_help
                .unwrap_or_else(|| Cow::Owned(format!("Type “{}” exactly.", challenge.phrase)));
            let field = Field::new(self.challenge_label).required(true).help(help);
            Entry::editor(ui, field, challenge.draft, "", |draft| {
                !challenge.phrase.is_empty() && draft == challenge.phrase
            })
        })?;
        Some(match action {
            Action::Accept => ConfirmResult::Confirmed,
            Action::Cancel => ConfirmResult::Cancelled,
            Action::Dismiss(reason) => ConfirmResult::Dismissed(reason),
        })
    }
}

/// A modal notice with a single acknowledgment action.
#[must_use = "Call show to render the alert"]
pub struct AlertDialog<'a> {
    preset: Preset<'a>,
    open: &'a mut bool,
}

impl<'a> AlertDialog<'a> {
    /// Bind a stable modal ID, host-owned visibility, title and message.
    pub fn new(
        id: impl egui::AsIdSalt,
        open: &'a mut bool,
        title: impl Into<Cow<'a, str>>,
        message: impl Into<Cow<'a, str>>,
    ) -> Self {
        let mut preset = Preset::new(IdSalt::new(id), title.into(), message.into(), "OK");
        preset.role = egui::accesskit::Role::AlertDialog;
        Self { preset, open }
    }

    /// Set the acknowledgment action's label.
    pub fn acknowledge_label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.preset.accept = label.into();
        self
    }

    /// Set the preferred width, constrained by the viewport.
    pub fn width(mut self, width: ModalWidth) -> Self {
        self.preset.width = width;
        self
    }

    /// Set Modal dismissal and focus options.
    pub fn options(mut self, options: OverlayOptions) -> Self {
        self.preset.options = options;
        self
    }

    /// Render every frame, including while closed, for focus restoration.
    pub fn show(self, ctx: &Context) -> Option<AlertResult> {
        match self.preset.show(ctx, self.open, |_| Entry::ready())? {
            Action::Accept => Some(AlertResult::Acknowledged),
            Action::Dismiss(reason) => Some(AlertResult::Dismissed(reason)),
            Action::Cancel => None,
        }
    }
}

/// A modal single-line editor with a host-owned draft.
#[must_use = "Call show to render the prompt"]
pub struct PromptDialog<'a> {
    preset: Preset<'a>,
    open: &'a mut bool,
    draft: &'a mut String,
    label: Cow<'a, str>,
    placeholder: Cow<'a, str>,
    required: bool,
}

impl<'a> PromptDialog<'a> {
    /// Bind visibility and an editable draft to a stable modal ID.
    pub fn new(
        id: impl egui::AsIdSalt,
        open: &'a mut bool,
        title: impl Into<Cow<'a, str>>,
        message: impl Into<Cow<'a, str>>,
        draft: &'a mut String,
    ) -> Self {
        Self {
            preset: Preset::new(IdSalt::new(id), title.into(), message.into(), "Submit")
                .with_cancel(),
            open,
            draft,
            label: Cow::Borrowed("Response"),
            placeholder: Cow::Borrowed(""),
            required: false,
        }
    }

    /// Visible and accessible editor label.
    pub fn label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.label = label.into();
        self
    }

    /// Hint shown in the empty editor.
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Require at least one non-whitespace character to submit.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Set the submission action's label.
    pub fn submit_label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.preset.accept = label.into();
        self
    }

    /// Set the Cancel action's label.
    pub fn cancel_label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.preset.cancel = Some(label.into());
        self
    }

    /// Set the preferred width, constrained by the viewport.
    pub fn width(mut self, width: ModalWidth) -> Self {
        self.preset.width = width;
        self
    }

    /// Set Modal dismissal and focus options.
    pub fn options(mut self, options: OverlayOptions) -> Self {
        self.preset.options = options;
        self
    }

    /// Render every frame, including while closed, for focus restoration.
    /// Only submission returns text. Every outcome leaves the draft with the host.
    pub fn show(self, ctx: &Context) -> Option<PromptResult> {
        let action = self.preset.show(ctx, self.open, |ui| {
            let field = Field::new(self.label).required(self.required);
            Entry::editor(ui, field, self.draft, &self.placeholder, |draft| {
                !self.required || !draft.trim().is_empty()
            })
        })?;
        Some(match action {
            Action::Accept => PromptResult::Submitted(self.draft.clone()),
            Action::Cancel => PromptResult::Cancelled,
            Action::Dismiss(reason) => PromptResult::Dismissed(reason),
        })
    }
}
