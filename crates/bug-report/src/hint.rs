//! The status bar's hint: what the thing under the pointer does, or what to click next. Any
//! window sets it while drawing (a hovered tooltip through [`HoverHint`], a tool's next step
//! through [`hint`]); the status bar shows it in place of the last message while it is fresh.
//! Kept here, the one egui crate every window shares.

use eframe::egui;

/// Where the hint is kept: its text and the pass that set it.
fn id() -> egui::Id {
    egui::Id::unique("status_hint")
}

/// Sets this frame's hint.
pub fn hint(ctx: &egui::Context, text: &str) {
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(id(), (pass, text.to_owned())));
}

/// The hint set this frame or the last (the status bar may be drawn before what sets it).
pub fn current(ctx: &egui::Context) -> Option<String> {
    let pass = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<(u64, String)>(id()))
        .filter(|(set, _)| pass.saturating_sub(*set) <= 1)
        .map(|(_, text)| text)
}

/// Where what holding keys does is kept: each offer's keys, words and the pass that set it.
fn held_id() -> egui::Id {
    egui::Id::unique("status_held_keys")
}

/// The keys as a shortcut keeps them: Ctrl (or ⌘ on a Mac) as egui's command.
fn logical(m: egui::Modifiers) -> egui::Modifiers {
    let mut out = egui::Modifiers::NONE;
    if m.command || m.ctrl || m.mac_cmd {
        out |= egui::Modifiers::COMMAND;
    }
    if m.alt {
        out |= egui::Modifiers::ALT;
    }
    if m.shift {
        out |= egui::Modifiers::SHIFT;
    }
    out
}

/// Says what holding `keys` does where the pointer is this frame (`text`, the keys written
/// in it as their shortcut writes them): while exactly those keys are held, the status bar
/// shows every such offer in place of the hint ([`held`]).
pub fn offer_held(ctx: &egui::Context, keys: egui::Modifiers, text: &str) {
    let pass = ctx.cumulative_pass_nr();
    let keys = logical(keys);
    ctx.data_mut(|d| {
        let mut offers: Vec<(u64, egui::Modifiers, String)> =
            d.get_temp(held_id()).unwrap_or_default();
        offers.retain(|(set, k, t)| pass.saturating_sub(*set) <= 1 && !(*k == keys && t == text));
        offers.push((pass, keys, text.to_owned()));
        d.insert_temp(held_id(), offers);
    });
}

/// What the keys held now do where the pointer is, offered this frame or the last
/// ([`offer_held`]); `None` with no key held, or none offered for those.
pub fn held(ctx: &egui::Context) -> Option<String> {
    let now = logical(ctx.input(|i| i.modifiers));
    if now.is_none() {
        return None;
    }
    let pass = ctx.cumulative_pass_nr();
    let offers: Vec<(u64, egui::Modifiers, String)> =
        ctx.data(|d| d.get_temp(held_id())).unwrap_or_default();
    let said: Vec<String> = offers
        .into_iter()
        .filter(|(set, keys, _)| pass.saturating_sub(*set) <= 1 && *keys == now)
        .map(|(_, _, text)| text)
        .collect();
    (!said.is_empty()).then(|| said.join("   ·   "))
}

/// A tooltip that is the status bar's hint too while hovered.
pub trait HoverHint {
    #[expect(
        clippy::return_self_not_must_use,
        reason = "as egui's on_hover_text, the response is often not wanted"
    )]
    fn on_hover_hint(self, text: impl Into<egui::WidgetText>) -> Self;
}

impl HoverHint for egui::Response {
    fn on_hover_hint(self, text: impl Into<egui::WidgetText>) -> Self {
        let text = text.into();
        if self.hovered() {
            hint(&self.ctx, text.text());
        }
        self.on_hover_text(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_held_keys_do_shows_only_while_exactly_those_are_held() {
        let ctx = egui::Context::default();
        let frame = |ctx: &egui::Context, held: egui::Modifiers| {
            let mut input = egui::RawInput::default();
            input.events.push(egui::Event::ModifiersChanged(held));
            input
                .events
                .push(egui::Event::PointerMoved(egui::pos2(1.0, 1.0)));
            // no renderer takes a headless frame's texture changes
            ctx.run_ui(input, |ui| {
                offer_held(ui.ctx(), egui::Modifiers::ALT, "Alt+drag: from the centre");
                offer_held(ui.ctx(), egui::Modifiers::COMMAND, "Ctrl+drag: square");
                offer_held(ui.ctx(), egui::Modifiers::ALT, "Alt+click: every pair");
            })
            .textures_delta
            .clear();
        };
        frame(&ctx, egui::Modifiers::NONE);
        assert_eq!(held(&ctx), None, "nothing held");
        frame(&ctx, egui::Modifiers::ALT);
        assert_eq!(
            held(&ctx).as_deref(),
            Some("Alt+drag: from the centre   ·   Alt+click: every pair"),
            "each Alt offer once, none of Ctrl's"
        );
        // Ctrl on Linux comes with both ctrl and command
        frame(&ctx, egui::Modifiers::CTRL | egui::Modifiers::COMMAND);
        assert_eq!(held(&ctx).as_deref(), Some("Ctrl+drag: square"));
        frame(&ctx, egui::Modifiers::ALT | egui::Modifiers::SHIFT);
        assert_eq!(held(&ctx), None, "Alt+Shift does neither");
    }

    #[test]
    fn a_hovered_tooltip_is_the_hint_until_the_frame_after_next() {
        let ctx = egui::Context::default();
        let mut input = egui::RawInput::default();
        input
            .events
            .push(egui::Event::PointerMoved(egui::pos2(10.0, 10.0)));
        let run = |ctx: &egui::Context, input: egui::RawInput, hover: bool| {
            // no renderer takes a headless frame's texture changes
            ctx.run_ui(input, |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let r = ui.button("Go");
                    if hover {
                        let _ = r.on_hover_hint("Goes");
                    }
                });
            })
            .textures_delta
            .clear();
        };
        run(&ctx, input.clone(), true);
        run(&ctx, input, true);
        assert_eq!(current(&ctx).as_deref(), Some("Goes"));
        run(&ctx, egui::RawInput::default(), false);
        run(&ctx, egui::RawInput::default(), false);
        assert_eq!(current(&ctx), None, "gone once nothing sets it");
    }
}
