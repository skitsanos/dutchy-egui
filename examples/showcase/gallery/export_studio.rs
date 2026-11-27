mod tasks;

use super::media::art;
use dutchy_egui::{
    Button, Checkbox, Field, Icon, Image, ImageFit, Modal, ModalWidth, OptionTile, OptionTileGroup,
    OverlayOptions, Sidebar, SidebarItem, Text, TextColor, Textarea, tokens::space,
};
use egui::{Id, TextureHandle, Ui, load::SizedTexture};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Destination {
    Drafts,
    Ready,
    Exports,
}

impl Destination {
    fn label(self) -> &'static str {
        match self {
            Self::Drafts => "Drafts",
            Self::Ready => "Ready",
            Self::Exports => "Exports",
        }
    }
}

pub struct ExportStudio {
    destination: Destination,
    compact: bool,
    open: bool,
    format: Option<(u16, u16)>,
    note: String,
    note_height: f32,
    previews: Option<Vec<TextureHandle>>,
    queue: tasks::ExportQueue,
}

impl Default for ExportStudio {
    fn default() -> Self {
        Self {
            destination: Destination::Drafts,
            compact: false,
            open: false,
            format: Some((1, 1)),
            note: "Keep the skyline centered in the frame.".into(),
            note_height: 120.0,
            previews: None,
            queue: tasks::ExportQueue::default(),
        }
    }
}

impl ExportStudio {
    pub fn show(&mut self, ui: &mut Ui) {
        ui.add(Text::heading("Export workspace"));
        ui.add(Checkbox::new(
            "compact",
            &mut self.compact,
            "Compact navigation",
        ));
        ui.add_space(space::SM);
        let opener = if ui.available_width() >= space::MAJOR * 8.0 {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = space::LG;
                ui.vertical(|ui| self.destinations(ui));
                ui.vertical(|ui| self.project(ui)).inner
            })
            .inner
        } else {
            self.destinations(ui);
            ui.add_space(space::LG);
            self.project(ui)
        };
        ui.add_space(space::LG);
        self.queue.show(ui, opener);
        self.dialog(ui, opener);
    }

    fn destinations(&mut self, ui: &mut Ui) {
        let items = [
            SidebarItem::new(Destination::Drafts, "Drafts", Icon::List).count(12),
            SidebarItem::new(Destination::Ready, "Ready", Icon::Check).count(3),
            SidebarItem::new(Destination::Exports, "Exports", Icon::Download)
                .separator_before(true),
        ];
        let response = Sidebar::new("workspace", &items)
            .accessible_name("Export destinations")
            .active(&self.destination)
            .compact(self.compact)
            .show(ui);
        if let Some(destination) = response.requested {
            self.destination = destination;
        }
    }

    fn project(&mut self, ui: &mut Ui) -> Id {
        ui.add(Text::label(self.destination.label()).color(TextColor::Muted));
        ui.add(Text::heading("Evening skyline"));
        let response = ui.add(Button::new("Set export options"));
        if response.clicked() {
            self.open = true;
        }
        response.id
    }

    fn dialog(&mut self, ui: &Ui, opener: Id) {
        if self.open && self.previews.is_none() {
            self.previews = Some(art::textures(ui.ctx()));
        }
        let preview = self.previews.as_ref().and_then(|images| images.last());
        let ratio = self.format.unwrap_or((1, 1));
        let options = [
            ((1, 1), "Square 1:1"),
            ((3, 4), "Portrait 3:4"),
            ((4, 3), "Classic 4:3"),
            ((9, 16), "Tall 9:16"),
            ((16, 9), "Wide 16:9"),
        ]
        .map(|((w, h), label)| OptionTile::new((w, h), label).aspect_ratio(w, h));
        let result = Modal::new("export", &mut self.open, "Export options")
            .width(ModalWidth::Large)
            .options(OverlayOptions::default().return_focus(opener))
            .show_split(
                ui.ctx(),
                |ui| {
                    if let Some(texture) = preview {
                        let aspect = f32::from(ratio.0) / f32::from(ratio.1);
                        let width = ui.available_width().min(space::MAJOR * 4.0 * aspect);
                        Image::new(
                            "skyline",
                            SizedTexture::from_handle(texture),
                            "Evening skyline",
                        )
                        .width(width)
                        .height(width / aspect)
                        .fit(ImageFit::Cover)
                        .show(ui);
                    }
                    ui.add(Text::label("Evening skyline").color(TextColor::Muted));
                },
                |ui| {
                    Field::new("Canvas ratio").show(ui, |ui| {
                        let response = ui.add(
                            OptionTileGroup::new("format", &mut self.format, &options)
                                .accessible_name("Canvas ratio"),
                        );
                        if response.changed() {
                            ui.ctx().request_repaint();
                        }
                        response
                    });
                    ui.add_space(space::SM);
                    Field::new("Export notes").show(ui, |ui| {
                        ui.add(
                            Textarea::new("note", &mut self.note)
                                .accessible_name("Export notes")
                                .char_limit(500)
                                .show_count(true)
                                .resizable(
                                    &mut self.note_height,
                                    space::HERO_LARGE..=space::MAJOR * 4.0,
                                ),
                        )
                    });
                    ui.add_space(space::SM);
                    ui.add(Button::new("Queue export")).clicked()
                },
            );
        if result.is_some_and(|result| result.inner.1) {
            self.queue.enqueue(ui.input(|i| i.time), ratio);
            self.open = false;
            ui.ctx().request_repaint();
        }
    }
}
