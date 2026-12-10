//! The window's chrome drawn the same way everywhere: how a menu's groups are set apart
//! (Options ▸ Appearance ▸ Menu groups).

use super::egui;
use crate::options::MenuGroups;

/// A window's main action (Save Toolpaths, Trace, Replace): filled and bold, so the next
/// step stands out from the buttons beside it.
pub(super) fn primary(ui: &egui::Ui, text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(text).strong()).fill(ui.visuals().selection.bg_fill)
}

/// The welcome's dark wood: the main button, the carved progress, a picked page's mark.
pub(super) const WALNUT: egui::Color32 = egui::Color32::from_rgb(0x6b, 0x45, 0x2a);
/// The welcome's light wood.
pub(super) const BIRCH: egui::Color32 = egui::Color32::from_rgb(0xd9, 0xb3, 0x82);
/// A muted rust: what is new, a New badge.
pub(crate) const RUST: egui::Color32 = egui::Color32::from_rgb(0xa0, 0x58, 0x3c);

/// The one button a welcome or new-settings window wants pressed: walnut, its words light.
pub(super) fn walnut(text: impl Into<String>) -> egui::Button<'static> {
    let words = egui::RichText::new(text)
        .strong()
        .color(egui::Color32::from_rgb(0xfa, 0xf3, 0xe8));
    egui::Button::new(words).fill(WALNUT)
}

/// How long a screen, page or tab takes to fade in, in seconds.
const FADE_SECONDS: f64 = 0.18;

/// Keeps Options ▸ Appearance ▸ Screen transitions where every page can read it.
pub(super) fn set_transitions(ctx: &egui::Context, on: bool) {
    ctx.data_mut(|d| d.insert_temp(transitions_id(), on));
}

fn transitions_id() -> egui::Id {
    egui::Id::unique("screen_transitions")
}

/// Whether screens, pages and tabs fade in as they change (see [`set_transitions`]); off
/// until it is set, so a window drawn on its own (a test, a screenshot) never fades.
pub(super) fn transitions(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp(transitions_id())).unwrap_or(false)
}

/// Fades in what `ui` shows next while `showing` (the page, tab or screen it shows) is new
/// at `id`: what changed comes up over a moment, so the eye sees it change. Nothing the first
/// time `id` is drawn, and nothing with screen transitions off.
pub(super) fn fade_in(
    ui: &mut egui::Ui,
    id: egui::Id,
    showing: impl std::hash::Hash + std::fmt::Debug,
) {
    if !transitions(ui.ctx()) {
        return;
    }
    let key = egui::Id::unique(showing);
    let now = ui.input(|i| i.time);
    let since = match ui.data(|d| d.get_temp::<(egui::Id, f64)>(id)) {
        Some((was, since)) if was == key => since,
        // a change: it fades in from now
        Some(_) => {
            ui.data_mut(|d| d.insert_temp(id, (key, now)));
            now
        }
        // the first time: already there
        None => {
            ui.data_mut(|d| d.insert_temp(id, (key, f64::NEG_INFINITY)));
            return;
        }
    };
    #[expect(clippy::cast_possible_truncation, reason = "a share from 0 to 1")]
    let done = ((now - since) / FADE_SECONDS).clamp(0.0, 1.0) as f32;
    if done < 1.0 {
        ui.multiply_opacity(egui::emath::easing::cubic_out(done));
        ui.ctx().request_repaint();
    }
}

/// Keeps Options ▸ Appearance ▸ Menu groups where every menu can read it.
pub(super) fn set_menu_groups(ctx: &egui::Context, groups: MenuGroups) {
    ctx.data_mut(|d| d.insert_temp(menu_groups_id(), groups));
}

fn menu_groups_id() -> egui::Id {
    egui::Id::unique("menu_groups")
}

/// How a menu's groups are set apart (see [`set_menu_groups`]).
pub(super) fn menu_groups(ctx: &egui::Context) -> MenuGroups {
    ctx.data(|d| d.get_temp(menu_groups_id()))
        .unwrap_or_default()
}

/// One group of a menu or drop-down, the `n`th from the top: after a thin line (Lines), or in
/// a box of its own (Boxes); its items one under another, filling its width.
pub(super) fn menu_group(ui: &mut egui::Ui, n: usize, add: impl FnOnce(&mut egui::Ui)) {
    let fill = |ui: &mut egui::Ui| {
        ui.set_min_width(ui.available_width());
        ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), add);
    };
    match menu_groups(ui.ctx()) {
        MenuGroups::Boxes => {
            egui::Frame::group(ui.style()).show(ui, fill);
        }
        MenuGroups::Lines => {
            if n > 0 {
                ui.add(egui::Separator::default().spacing(ui.spacing().item_spacing.y * 2.0));
            }
            fill(ui);
        }
    }
}

/// The room a dividing line takes across, as egui's own separator leaves.
const LINE_ROOM: f32 = 6.0;

/// A floating list's `title`, a line under it and its `body`, the line only as wide as what
/// the list shows. egui's separator is as long as the room it is given, and a list floating
/// over the view is given the window, so it would stretch the list to the window's edge.
pub(super) fn titled<R>(
    ui: &mut egui::Ui,
    title: impl FnOnce(&mut egui::Ui),
    body: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    title(ui);
    let (room, _) = ui.allocate_exact_size(egui::vec2(0.0, LINE_ROOM), egui::Sense::hover());
    let shown = body(ui);
    let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
    ui.painter()
        .hline(ui.min_rect().x_range(), room.center().y, stroke);
    shown
}

/// `left` and `right` side by side with an upright line between them, only as tall as the
/// taller of the two (see [`titled`] for why not egui's separator); both sides draw from
/// `state`.
pub(super) fn beside<S, R>(
    ui: &mut egui::Ui,
    state: &mut S,
    left: impl FnOnce(&mut egui::Ui, &mut S) -> R,
    right: impl FnOnce(&mut egui::Ui, &mut S),
) -> R {
    ui.horizontal_top(|ui| {
        let shown = left(ui, state);
        let (room, _) = ui.allocate_exact_size(egui::vec2(LINE_ROOM, 0.0), egui::Sense::hover());
        right(ui, state);
        let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
        ui.painter()
            .vline(room.center().x, ui.min_rect().y_range(), stroke);
        shown
    })
    .inner
}

/// The frame of a panel inside a page, form or window: no second margin at its sides (its
/// parent has one) and no fill of its own, so its edges line up with what is above it.
pub(super) fn nested() -> egui::Frame {
    egui::Frame::NONE.inner_margin(egui::Margin::symmetric(0, 2))
}

#[cfg(test)]
mod tests {
    use super::egui;

    /// The opacity what follows [`super::fade_in`] is drawn with, at `time`, showing `showing`.
    fn opacity_at(ctx: &egui::Context, time: f64, showing: u32) -> f32 {
        let input = egui::RawInput {
            time: Some(time),
            ..Default::default()
        };
        let mut seen = 0.0;
        let mut output = ctx.run_ui(input, |ui| {
            super::fade_in(ui, egui::Id::unique("fade_test"), showing);
            seen = ui.opacity();
        });
        output.textures_delta.clear();
        seen
    }

    #[test]
    fn a_change_fades_in_and_settles_and_the_first_showing_never_fades() {
        let ctx = egui::Context::default();
        super::set_transitions(&ctx, true);
        assert!(
            (opacity_at(&ctx, 0.0, 1) - 1.0).abs() < f32::EPSILON,
            "first"
        );
        assert!(
            (opacity_at(&ctx, 1.0, 1) - 1.0).abs() < f32::EPSILON,
            "unchanged"
        );
        let start = opacity_at(&ctx, 2.0, 2);
        assert!(start < 0.01, "a change starts faded: {start}");
        let midway = opacity_at(&ctx, 2.0 + super::FADE_SECONDS / 2.0, 2);
        assert!(midway > start && midway < 1.0, "{midway}");
        let settled = opacity_at(&ctx, 2.0 + super::FADE_SECONDS, 2);
        assert!((settled - 1.0).abs() < f32::EPSILON, "{settled}");
    }

    #[test]
    fn with_screen_transitions_off_nothing_fades() {
        let ctx = egui::Context::default();
        super::set_transitions(&ctx, false);
        opacity_at(&ctx, 0.0, 1);
        assert!((opacity_at(&ctx, 1.0, 2) - 1.0).abs() < f32::EPSILON);
    }
}
