use dutchy_egui::{
    AlertDialog, AlertResult, Button, ButtonVariant, ConfirmDialog, ConfirmResult, OverlayOptions,
    PromptDialog, PromptResult, Text, TextColor, tokens::space,
};
use egui::{Context, Id, Ui};

pub struct DialogPresets {
    confirm: bool,
    alert: bool,
    prompt: bool,
    opener: Option<Id>,
    challenge: String,
    draft: String,
    project: String,
    archives: usize,
    acknowledged: bool,
}

impl Default for DialogPresets {
    fn default() -> Self {
        Self {
            confirm: false,
            alert: false,
            prompt: false,
            opener: None,
            challenge: String::new(),
            draft: String::new(),
            project: "Evening skyline".into(),
            archives: 0,
            acknowledged: false,
        }
    }
}

impl DialogPresets {
    pub fn show(&mut self, ui: &mut Ui) {
        ui.add(Text::heading("Dialog presets"));
        ui.add(Text::new(format!("Project: {}", self.project)));
        ui.add_space(space::SM);
        ui.horizontal_wrapped(|ui| {
            let alert = ui.add(Button::new("Show export notice").variant(ButtonVariant::Outline));
            if alert.clicked() {
                self.alert = true;
                self.opener = Some(alert.id);
            }
            let prompt = ui.add(Button::new("Rename project"));
            if prompt.clicked() {
                self.prompt = true;
                self.opener = Some(prompt.id);
                self.draft.clone_from(&self.project);
            }
            let confirm =
                ui.add(Button::new("Archive project").variant(ButtonVariant::Destructive));
            if confirm.clicked() {
                self.confirm = true;
                self.opener = Some(confirm.id);
                self.challenge.clear();
            }
        });
        ui.add_space(space::SM);
        ui.add(Text::new(format!("Sample archives: {}", self.archives)).color(TextColor::Muted));
        if self.acknowledged {
            ui.add(Text::new("Export notice acknowledged.").color(TextColor::Muted));
        }
    }

    pub fn render(&mut self, ctx: &Context) {
        let mut options = OverlayOptions::default().dismiss_on_backdrop(false);
        options.return_focus = self.opener;
        let notice = AlertDialog::new(
            "export-notice",
            &mut self.alert,
            "Export complete",
            "The sample project is ready to download.",
        )
        .acknowledge_label("Got it")
        .options(options.clone())
        .show(ctx);
        if notice == Some(AlertResult::Acknowledged) {
            self.acknowledged = true;
        }

        let rename = PromptDialog::new(
            "rename-project",
            &mut self.prompt,
            "Rename project",
            "Choose a new name for the sample project.",
            &mut self.draft,
        )
        .label("Project name")
        .required(true)
        .submit_label("Save name")
        .options(options.clone())
        .show(ctx);
        if let Some(PromptResult::Submitted(name)) = rename {
            self.project = name;
        }

        let archive = ConfirmDialog::new(
            "archive-project",
            &mut self.confirm,
            "Archive project?",
            "Archiving in this demo increments the sample counter.",
        )
        .destructive(true)
        .confirm_label("Archive")
        .require_text(&mut self.challenge, "ARCHIVE")
        .options(options)
        .show(ctx);
        if archive == Some(ConfirmResult::Confirmed) {
            self.archives += 1;
        }
    }
}
