use egui::{Context, Event, Key, LayerId, Order, Ui, containers::menu::MenuState};

/// Popups that the content rendered in this pass.
#[derive(Default)]
pub(super) struct Children {
    pub layers: Vec<LayerId>,
    pub escape: Escape,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Escape {
    #[default]
    None,
    /// The children saw this pass's key and left it unconsumed.
    GivenToChildren,
    /// All children that saw Escape in the previous pass are still open.
    Unanswered,
}

/// Record the content's popups for a click, Escape, or a pending dismissal.
pub(super) fn show_content<R>(
    ui: &mut Ui,
    children: &mut Children,
    previous_escape: &[LayerId],
    content: impl FnOnce(&mut Ui) -> R,
) -> R {
    let ctx = ui.ctx().clone();
    let acted = ctx.input(|input| input.pointer.any_click() || input.key_pressed(Key::Escape));
    if previous_escape.is_empty() && !acted {
        return content(ui);
    }

    // Compare the foreground paint before and after the content call to
    // identify its popup layers. egui records MenuState for Popup::show
    // with either memory-backed or host-owned open state.
    let layer = ui.layer_id();
    let before = foreground_paint(&ctx, layer);
    let result = content(ui);
    let after = foreground_paint(&ctx, layer);
    ctx.data(|data| {
        children.layers.extend(
            after
                .into_iter()
                .filter(|entry| !before.contains(entry))
                .map(|(layer, _)| layer)
                .filter(|layer| {
                    data.get_temp::<MenuState>(layer.id.with(MenuState::ID))
                        .is_some()
                }),
        );
    });
    if !previous_escape.is_empty()
        && previous_escape
            .iter()
            .all(|layer| children.layers.contains(layer))
    {
        children.escape = Escape::Unanswered;
    } else if !children.layers.is_empty() && ctx.input(|input| input.key_pressed(Key::Escape)) {
        // A child popup closes on Escape without consuming it. Clear the
        // key before the enclosing Popup and any enclosing Modal evaluate
        // dismissal. The next pass checks that a child did close.
        children.escape = Escape::GivenToChildren;
        ctx.input_mut(|input| {
            input.events.retain(|event| {
                !matches!(
                    event,
                    Event::Key {
                        key: Key::Escape,
                        pressed: true,
                        ..
                    }
                )
            });
        });
    }
    result
}

fn foreground_paint(ctx: &Context, parent: LayerId) -> Vec<(LayerId, usize)> {
    let visible = ctx.memory(|memory| memory.areas().visible_layer_ids());
    ctx.graphics(|graphics| {
        visible
            .into_iter()
            .filter(|layer| *layer != parent && layer.order == Order::Foreground)
            .filter_map(|layer| {
                let count = graphics.get(layer)?.next_idx().0;
                (count > 0).then_some((layer, count))
            })
            .collect()
    })
}
