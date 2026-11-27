use super::CollectionState;
use dutchy_egui::{
    Button, ButtonVariant, Checkbox, ControlSize, FilterChipGroup, FilterChipItem, Popover, Text,
    TextColor, tokens::space,
};
use egui::Ui;

impl CollectionState {
    pub(super) fn filters(&mut self, ui: &mut Ui) {
        let labels = ["All artworks", "Architecture", "Graphic"];
        let selected = &mut self.category;
        let saved = &mut self.only_saved;
        let active = *selected != 0 || *saved;
        ui.horizontal_wrapped(|ui| {
            Popover::new("artwork-filters", &mut self.filters_open, "Artwork filters")
                .enabled(self.selected.is_none())
                .show(
                    ui,
                    |ui| {
                        ui.add(
                            Button::new("Filters")
                                .size(ControlSize::Small)
                                .variant(if active {
                                    ButtonVariant::Secondary
                                } else {
                                    ButtonVariant::Outline
                                }),
                        )
                    },
                    |ui| {
                        ui.add(Text::label("Artwork type"));
                        let items = labels
                            .into_iter()
                            .enumerate()
                            .map(|(key, label)| FilterChipItem::new(key as u8, label))
                            .collect::<Vec<_>>();
                        let result = FilterChipGroup::new("artwork-type", &items)
                            .accessible_name("Artwork type")
                            .show(ui, |key| *key == *selected);
                        for request in result.requests {
                            if request.selected {
                                *selected = request.key;
                            }
                        }
                        ui.add_space(space::SM);
                        ui.add(Checkbox::new("saved-only", saved, "Saved only"));
                        ui.add_space(space::SM);
                        if ui
                            .add(Button::new("Done").size(ControlSize::Small))
                            .clicked()
                        {
                            ui.close();
                        }
                    },
                );
            if *selected != 0 {
                ui.add(Text::new(labels[*selected as usize]).color(TextColor::Muted));
            }
            if *saved {
                ui.add(Text::new("Saved artworks").color(TextColor::Muted));
            }
        });
    }
}
