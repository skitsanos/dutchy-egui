use egui::{EventFilter, Id, Key, Modifiers, Ui};

#[derive(Clone, Copy)]
pub(super) enum Axis {
    Horizontal,
    Vertical,
    Both,
}

/// Move only within this component, skipping disabled entries supplied by callers.
pub(super) fn navigate(ui: &Ui, ids: &[Id], axis: Axis) -> Option<Id> {
    if !ui.is_enabled() || !ui.memory(|memory| memory.allows_interaction(ui.layer_id())) {
        return None;
    }
    let focused = ui.memory(|memory| memory.focused());
    let current = ids.iter().position(|id| Some(*id) == focused)?;
    let destination = ui.input_mut(|input| {
        let mut consume = |horizontal, vertical| {
            (!matches!(axis, Axis::Vertical) && input.consume_key(Modifiers::NONE, horizontal))
                || (!matches!(axis, Axis::Horizontal)
                    && input.consume_key(Modifiers::NONE, vertical))
        };
        if consume(Key::ArrowRight, Key::ArrowDown) {
            Some((current + 1) % ids.len())
        } else if consume(Key::ArrowLeft, Key::ArrowUp) {
            Some((current + ids.len() - 1) % ids.len())
        } else if input.consume_key(Modifiers::NONE, Key::Home) {
            Some(0)
        } else if input.consume_key(Modifiers::NONE, Key::End) {
            Some(ids.len() - 1)
        } else {
            None
        }
    })?;
    let id = ids[destination];
    ui.memory_mut(|memory| {
        memory.move_focus(egui::FocusDirection::None);
        memory.request_focus(id);
    });
    Some(id)
}

pub(super) fn lock_arrows(ui: &Ui, id: Id, axis: Axis) {
    ui.memory_mut(|memory| {
        memory.set_focus_lock_filter(
            id,
            EventFilter {
                horizontal_arrows: !matches!(axis, Axis::Vertical),
                vertical_arrows: !matches!(axis, Axis::Horizontal),
                ..Default::default()
            },
        )
    });
}
