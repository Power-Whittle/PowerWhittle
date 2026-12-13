//! The keys a dialog in a window of its own answers itself: the main window's shortcuts never
//! see a key pressed there. Esc closes the window, as its close box does (so a settings window
//! with changes waiting still asks first), and the key for Help on the Open Tool (F1 unless
//! it was changed) asks the app for the dialog's own help page.

use eframe::egui;

/// Where the key for a dialog's help is kept, as the app last set it.
fn help_key_id() -> egui::Id {
    egui::Id::unique("dialog_help_key")
}

/// Where the dialog whose help was asked for waits for the app to take it.
fn help_asked_id() -> egui::Id {
    egui::Id::unique("dialog_help_asked")
}

/// Where the pass a dialog last kept its keys in is kept: one for each window.
fn kept_id(viewport: egui::ViewportId) -> egui::Id {
    egui::Id::unique(("dialog_keeps_keys", viewport))
}

/// The key a dialog's help is asked for with until the app sets one.
const HELP_KEY: egui::KeyboardShortcut =
    egui::KeyboardShortcut::new(egui::Modifiers::NONE, egui::Key::F1);

/// Sets the key that asks for a dialog's help page: Help on the Open Tool's, as set in
/// Options; `None` while it has no key.
pub fn set_help_key(ctx: &egui::Context, key: Option<egui::KeyboardShortcut>) {
    ctx.data_mut(|d| d.insert_temp(help_key_id(), key));
}

/// The dialog (its id, as given to [`crate::dialog`]) whose help page was asked for since
/// this was last called.
pub fn take_help_asked(ctx: &egui::Context) -> Option<egui::Id> {
    ctx.data_mut(|d| d.remove_temp::<Option<egui::Id>>(help_asked_id()))
        .flatten()
}

/// Inside a dialog's drawing, while it takes keys for itself (a shortcut being set): Esc and
/// the help key go to it then, and neither closes the window nor opens help.
pub fn keep_keys(ui: &egui::Ui) {
    let ctx = ui.ctx();
    let pass = ctx.cumulative_pass_nr();
    // the id first: asking the viewport inside data_mut would wait on its own lock
    let id = kept_id(ctx.viewport_id());
    ctx.data_mut(|d| d.insert_temp(id, pass));
}

/// Whether the window being drawn kept its keys in the pass before this one (they are
/// looked at before its content runs again).
fn keys_kept(ctx: &egui::Context) -> bool {
    let id = kept_id(ctx.viewport_id());
    let kept = ctx.data(|d| d.get_temp::<u64>(id));
    kept.is_some_and(|pass| pass + 1 >= ctx.cumulative_pass_nr())
}

/// In a dialog window `id`, before its content runs, so a list or field that Esc closes
/// this frame still counts as open: asks for the dialog's help if its key was pressed.
/// Whether Esc asks for the window to close.
pub(crate) fn before_content(ctx: &egui::Context, id: egui::Id) -> bool {
    if keys_kept(ctx) {
        return false;
    }
    let key = ctx
        .data(|d| d.get_temp::<Option<egui::KeyboardShortcut>>(help_key_id()))
        .unwrap_or(Some(HELP_KEY));
    if let Some(key) = key
        && ctx.input_mut(|i| i.consume_shortcut(&key))
    {
        ctx.data_mut(|d| d.insert_temp(help_asked_id(), Some(id)));
        // the app answers in the main window's next frame
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }
    escape_closes(ctx) && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
}

/// Where the pass a dialog's window last ended with a text or number being typed in is kept.
fn typing_id(viewport: egui::ViewportId) -> egui::Id {
    egui::Id::unique(("dialog_typing", viewport))
}

/// In a dialog window, after its content has run: notes whether a text or number box is
/// being typed in. egui lets go of a box as soon as Esc comes in, before the window's
/// content runs, so the next pass's Esc looks here to see it left a box (#992).
pub(crate) fn after_content(ctx: &egui::Context) {
    if ctx.text_edit_focused() {
        let pass = ctx.cumulative_pass_nr();
        let id = typing_id(ctx.viewport_id());
        ctx.data_mut(|d| d.insert_temp(id, pass));
    }
}

/// Whether the window ended its last pass with a box being typed in.
fn typed_in_last_pass(ctx: &egui::Context) -> bool {
    let id = typing_id(ctx.viewport_id());
    let typed = ctx.data(|d| d.get_temp::<u64>(id));
    typed.is_some_and(|pass| pass + 1 >= ctx.cumulative_pass_nr())
}

/// Whether Esc would close the window now: not while a text is typed in (Esc leaves the
/// field), a list or menu is open (Esc closes it) or a question is asked over the window
/// (Esc answers it).
fn escape_closes(ctx: &egui::Context) -> bool {
    !ctx.text_edit_focused()
        && !typed_in_last_pass(ctx)
        && !egui::Popup::is_any_open(ctx)
        && ctx.memory(|m| m.is_above_modal_layer(egui::LayerId::background()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One pass of `ctx` with `events`, running `add` in its only window.
    fn pass(ctx: &egui::Context, events: Vec<egui::Event>, add: impl FnMut(&mut egui::Ui)) {
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let mut add = add;
        let mut output = ctx.run_ui(input, |ui| add(ui));
        // the font atlas was made: say it was taken, as a painter would
        output.textures_delta.clear();
    }

    fn key(key: egui::Key) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    #[test]
    fn esc_closes_and_the_help_key_asks_for_help() {
        let ctx = egui::Context::default();
        let id = egui::Id::unique("a_dialog");
        let mut closes = false;
        pass(&ctx, vec![key(egui::Key::Escape)], |ui| {
            closes = before_content(ui.ctx(), id);
        });
        assert!(closes);
        pass(&ctx, vec![key(egui::Key::F1)], |ui| {
            closes = before_content(ui.ctx(), id);
        });
        assert!(!closes);
        assert_eq!(take_help_asked(&ctx), Some(id));
        assert_eq!(take_help_asked(&ctx), None, "asked once");
    }

    #[test]
    fn a_dialog_keeping_its_keys_keeps_esc_and_help() {
        let ctx = egui::Context::default();
        let id = egui::Id::unique("a_dialog");
        pass(&ctx, vec![], |ui| keep_keys(ui));
        let mut closes = true;
        pass(
            &ctx,
            vec![key(egui::Key::Escape), key(egui::Key::F1)],
            |ui| {
                closes = before_content(ui.ctx(), id);
                keep_keys(ui);
            },
        );
        assert!(!closes);
        assert_eq!(take_help_asked(&ctx), None);
    }

    #[test]
    fn the_help_key_is_the_one_set() {
        let ctx = egui::Context::default();
        let id = egui::Id::unique("a_dialog");
        let f9 = egui::KeyboardShortcut::new(egui::Modifiers::NONE, egui::Key::F9);
        set_help_key(&ctx, Some(f9));
        pass(&ctx, vec![key(egui::Key::F1)], |ui| {
            before_content(ui.ctx(), id);
        });
        assert_eq!(take_help_asked(&ctx), None);
        pass(&ctx, vec![key(egui::Key::F9)], |ui| {
            before_content(ui.ctx(), id);
        });
        assert_eq!(take_help_asked(&ctx), Some(id));
    }

    #[test]
    fn esc_in_a_number_box_leaves_the_box_not_the_window() {
        // #992: Width in Machine Configuration, a number typed, then Esc
        let ctx = egui::Context::default();
        let id = egui::Id::unique("a_dialog");
        let mut value = 3.0;
        let mut step = |events: Vec<egui::Event>| {
            let (mut closes, mut field) = (false, egui::Rect::NOTHING);
            pass(&ctx, events, |ui| {
                closes = before_content(ui.ctx(), id);
                field = ui
                    .add(crate::number::Number::new(&mut value).name("Width"))
                    .rect;
                after_content(ui.ctx());
            });
            (closes, field)
        };
        let at = step(vec![]).1.center();
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        step(vec![
            egui::Event::PointerMoved(at),
            button(true),
            button(false),
        ]);
        step(vec![egui::Event::Text("5".into())]);
        assert!(
            !step(vec![key(egui::Key::Escape)]).0,
            "Esc leaves the box, not the window"
        );
        assert!(
            step(vec![key(egui::Key::Escape)]).0,
            "a second Esc closes the window"
        );
    }
}
