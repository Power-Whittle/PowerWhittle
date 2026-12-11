//! Where things were drawn on screen, by name, so the help pictures (`--help-pictures`) and
//! the tutorial videos (`--tutorial-capture`) can ring the button or setting a step is about,
//! whatever the window's layout, and a hint or a check can ring the setting it sends the person
//! to ([`spotlight`]). Keeping the places is off, and free, unless one of those is being taken.
//!
//! Names: `tool:<tool id>` for a tool's button, `field:<setting key>` for a form's setting
//! (its name and its box together), `button:<words>` for a form's own buttons, `list:<name>`
//! for the tab of a list in the browser (Sheets, Layers…), `machine:<setting>` for a setting
//! in Machine Configuration, `zone:<name>` for a keep-out zone in the views,
//! `ribbon-tab:<name>` for a tab of the Ribbon, `view2d` for the 2D view, `view-cube` and
//! `view-cube-home` for the 3D view's cube and its Home button, `status-bar` for the bar along
//! the bottom.

use eframe::egui;

fn on_id() -> egui::Id {
    egui::Id::unique("help-marks-on")
}

/// The name a keep-out zone called `name` is ringed by.
#[must_use]
pub fn zone(name: &str) -> String {
    format!("zone:{name}")
}

fn id(name: &str) -> egui::Id {
    egui::Id::unique(("help-mark", name))
}

/// Whether places are being noted.
pub fn on(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(on_id()).unwrap_or(false))
}

/// Starts noting places (the help pictures' run only).
pub fn switch_on(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(on_id(), true));
}

fn wanted_id() -> egui::Id {
    egui::Id::unique("help-mark-wanted")
}

/// Asks for `name` to be scrolled into view wherever it is drawn (a setting low on a long
/// form), until another is wanted.
pub fn want(ctx: &egui::Context, name: &str) {
    ctx.data_mut(|d| d.insert_temp(wanted_id(), name.to_owned()));
}

/// The name [`want`]ed, or rung by [`spotlight`] and not yet in sight: a form turns to the
/// tab it is on.
pub fn wanted_name(ctx: &egui::Context) -> Option<String> {
    ctx.data(|d| d.get_temp::<String>(wanted_id())).or_else(|| {
        let lit = ctx.data(|d| d.get_temp::<Lit>(spotlit_id()))?;
        if lit.seen {
            return None;
        }
        lit.names.into_iter().next()
    })
}

fn wanted(ctx: &egui::Context, name: &str) -> bool {
    ctx.data(|d| d.get_temp::<String>(wanted_id()))
        .is_some_and(|w| w == name)
}

/// What is rung, and whether it has been in sight since it was: from then on the person may
/// scroll away from it or turn to another tab.
#[derive(Clone)]
struct Lit {
    names: Vec<String>,
    seen: bool,
}

fn spotlit_id() -> egui::Id {
    egui::Id::unique("help-mark-spotlit")
}

/// Rings `name` wherever it is drawn until [`clear_spotlight`], and scrolls it into view
/// once: a setting a hint sends the person to (Turn on advanced rotary mode…).
pub fn spotlight(ctx: &egui::Context, name: &str) {
    spotlight_each(ctx, vec![name.to_owned()]);
}

/// [`spotlight`] on each of `names` at once.
pub fn spotlight_each(ctx: &egui::Context, names: Vec<String>) {
    ctx.data_mut(|d| d.insert_temp(spotlit_id(), Lit { names, seen: false }));
    ctx.request_repaint();
}

/// Stops ringing what [`spotlight`] rang.
pub fn clear_spotlight(ctx: &egui::Context) {
    ctx.data_mut(|d| d.remove::<Lit>(spotlit_id()));
}

/// Whether `name` is one [`spotlight`] rings.
pub fn spotlit(ctx: &egui::Context, name: &str) -> bool {
    ctx.data(|d| d.get_temp::<Lit>(spotlit_id()))
        .is_some_and(|lit| lit.names.iter().any(|n| n == name))
}

/// Whether what is rung has yet to be in sight.
pub fn seeking(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<Lit>(spotlit_id()))
        .is_some_and(|lit| !lit.seen)
}

/// Whether `name` is rung and has yet to be in sight: a folded section opens for it.
pub fn sought(ctx: &egui::Context, name: &str) -> bool {
    seeking(ctx) && spotlit(ctx, name)
}

/// Stops bringing what is rung into sight, still ringing it: it has been seen, or is not
/// shown where it was looked for.
pub fn stop_seeking(ctx: &egui::Context) {
    ctx.data_mut(|d| {
        if let Some(mut lit) = d.get_temp::<Lit>(spotlit_id()) {
            lit.seen = true;
            d.insert_temp(spotlit_id(), lit);
        }
    });
}

/// Notes that `name` was drawn at `rect` this frame, in `ui`; scrolls it into view when it is
/// [`want`]ed, and rings it when it is [`spotlight`]ed, bringing it into view the first time.
pub fn note(ui: &egui::Ui, name: &str, rect: egui::Rect) {
    let (ctx, view) = (ui.ctx(), ui.clip_rect());
    if keep(ctx, name, rect) && !view.contains_rect(rect) {
        ui.scroll_to_rect(rect, Some(egui::Align::Center));
    }
    if !spotlit(ctx, name) {
        return;
    }
    let stroke = egui::Stroke::new(2.0, ui.visuals().selection.stroke.color);
    ui.painter()
        .rect_stroke(ring(view, rect), 4.0, stroke, egui::StrokeKind::Inside);
    if !seeking(ctx) || ui.is_sizing_pass() {
        return;
    }
    if in_sight(view, rect) {
        stop_seeking(ctx);
    } else {
        // its name and first lines when it is taller than the view
        let tall = rect.height() > view.height();
        let align = if tall {
            egui::Align::Min
        } else {
            egui::Align::Center
        };
        ui.scroll_to_rect(rect, Some(align));
    }
}

/// The outside of the ring round `rect`: a little clear of it, but pulled in where `view` ends
/// beside it, as round something as wide as its panel, where its sides would not be drawn. A
/// side scrolled out of `view` stays out of it.
fn ring(view: egui::Rect, rect: egui::Rect) -> egui::Rect {
    let mut ring = rect.expand(5.0);
    ring.min.x = ring.min.x.max(view.min.x);
    ring.max.x = ring.max.x.min(view.max.x);
    if rect.min.y >= view.min.y - 1.0 {
        ring.min.y = ring.min.y.max(view.min.y);
    }
    if rect.max.y <= view.max.y + 1.0 {
        ring.max.y = ring.max.y.min(view.max.y);
    }
    ring
}

/// Whether `rect` is as far into `view` as scrolling can bring it: all its height, or its top
/// when it is taller than the view.
fn in_sight(view: egui::Rect, rect: egui::Rect) -> bool {
    let (top, bottom) = (view.top() - 1.0, view.bottom() + 1.0);
    let shows = |y: f32| (top..=bottom).contains(&y);
    shows(rect.top()) && (shows(rect.bottom()) || rect.height() > view.height())
}

/// Keeps where `name` was drawn, while noting is on; whether it is the one wanted.
fn keep(ctx: &egui::Context, name: &str, rect: egui::Rect) -> bool {
    on(ctx) && {
        ctx.data_mut(|d| d.insert_temp(id(name), rect));
        wanted(ctx, name)
    }
}

/// Lets go of where `name` was last drawn, so [`get`] finds it again only once it is drawn
/// anew (the How-to suite, before each tour step).
pub fn forget(ctx: &egui::Context, name: &str) {
    ctx.data_mut(|d| d.remove::<egui::Rect>(id(name)));
}

/// Where `name` was last drawn.
pub fn get(ctx: &egui::Context, name: &str) -> Option<egui::Rect> {
    ctx.data(|d| d.get_temp::<egui::Rect>(id(name)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_are_noted_only_once_switched_on() {
        let ctx = egui::Context::default();
        let rect = egui::Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(30.0, 40.0));
        assert!(!keep(&ctx, "tool:pocket_toolpath", rect));
        assert_eq!(get(&ctx, "tool:pocket_toolpath"), None, "off: nothing kept");
        switch_on(&ctx);
        assert!(!keep(&ctx, "tool:pocket_toolpath", rect), "not wanted");
        assert_eq!(get(&ctx, "tool:pocket_toolpath"), Some(rect));
        want(&ctx, "tool:pocket_toolpath");
        assert!(
            keep(&ctx, "tool:pocket_toolpath", rect),
            "wanted: scrolled to"
        );
        assert_eq!(get(&ctx, "tool:profile_toolpath"), None);
    }

    #[test]
    fn what_is_rung_is_sought_only_until_it_has_been_seen() {
        let ctx = egui::Context::default();
        spotlight(&ctx, "field:depth");
        assert_eq!(wanted_name(&ctx).as_deref(), Some("field:depth"));
        stop_seeking(&ctx);
        assert_eq!(wanted_name(&ctx), None, "free to turn to another tab");
        assert!(spotlit(&ctx, "field:depth"), "still rung");
        // rung again: brought into sight again
        spotlight(&ctx, "field:depth");
        assert!(seeking(&ctx));
        clear_spotlight(&ctx);
        assert!(!spotlit(&ctx, "field:depth"));
        assert_eq!(wanted_name(&ctx), None);
    }

    #[test]
    fn a_ring_shows_all_its_sides_round_something_as_wide_as_its_panel() {
        let at = |x0, y0, x1, y1| egui::Rect::from_min_max(egui::pos2(x0, y0), egui::pos2(x1, y1));
        let panel = at(0.0, 0.0, 200.0, 400.0);
        let small = at(50.0, 50.0, 100.0, 70.0);
        assert_eq!(ring(panel, small), small.expand(5.0), "clear of it");
        let wide = at(0.0, 0.0, 200.0, 150.0);
        assert_eq!(ring(panel, wide), at(0.0, 0.0, 200.0, 155.0), "pulled in");
        let scrolled = at(0.0, -80.0, 200.0, 150.0);
        assert_eq!(
            ring(panel, scrolled),
            at(0.0, -85.0, 200.0, 155.0),
            "its top is still up there"
        );
    }

    #[test]
    fn a_setting_taller_than_the_view_is_in_sight_once_its_top_is() {
        let view = egui::Rect::from_min_size(egui::pos2(0.0, 100.0), egui::vec2(50.0, 100.0));
        let at = |y: f32, height: f32| {
            egui::Rect::from_min_size(egui::pos2(0.0, y), egui::vec2(80.0, height))
        };
        assert!(
            in_sight(view, at(120.0, 40.0)),
            "wider than the view is fine"
        );
        assert!(!in_sight(view, at(180.0, 40.0)), "cut off at the bottom");
        assert!(
            in_sight(view, at(100.0, 300.0)),
            "its top is all there is room for"
        );
        assert!(!in_sight(view, at(50.0, 300.0)));
    }
}
