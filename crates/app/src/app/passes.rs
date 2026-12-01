//! Edit Passes: a window over a toolpath form showing each pass down to the cut depth as a
//! line through the material, where passes are clicked on (or off), dragged, spread evenly,
//! set to a pass depth of the toolpath's own, or made to leave a thin last pass. Kept on the
//! form's tool as `passes`, `step` and `last_pass`.

use super::trimmed;
use crate::form;
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint;
use powerwhittle_bug_report::number::Number;
use powerwhittle_core::document::Units;
use powerwhittle_core::toolpath::Tool;
use powerwhittle_i18n::tr;
use serde_json::Value;

/// The Edit Passes… button under a form's tool, and its window while open. `even` is the
/// setting for a pass depth that does not go into the cut evenly (even passes no deeper
/// than it, rather than a shorter last pass). Whether the passes changed.
pub(super) fn edit_passes(ui: &mut egui::Ui, params: &mut Value, units: Units, even: bool) -> bool {
    let Some(depth) = cut_depth(params) else {
        return false;
    };
    let Ok(mut tool) = serde_json::from_value::<Tool>(params["tool"].clone()) else {
        return false;
    };
    let id = egui::Id::unique("edit_passes");
    let mut open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    if ui
        .button(tr!("passes-edit-passes-2"))
        .on_hover_hint(tr!("passes-see-and-set-each-pass"))
        .clicked()
    {
        open = true;
    }
    let before = kept(&tool);
    if open {
        egui::Window::new(tr!("passes-edit-passes"))
            .id(egui::Id::unique("edit_passes_window"))
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .show(ui.ctx(), |ui| editor(ui, &mut tool, depth, units, even));
    }
    ui.data_mut(|d| d.insert_temp(id, open));
    let changed = before != kept(&tool);
    if changed {
        // so a deeper cut later goes on below them at the pass depth
        tool.passes_for = if tool.passes.is_empty() { 0.0 } else { depth };
        params["tool"] = serde_json::to_value(&tool).expect("a tool serialises");
    }
    changed
}

/// What Edit Passes sets on a tool, to tell whether it changed.
fn kept(tool: &Tool) -> (Vec<f64>, f64, f64, bool) {
    (
        tool.passes.clone(),
        tool.last_pass,
        tool.step,
        tool.step_even,
    )
}

/// The depth a form cuts to, which Edit Passes splits: its `depth` (Fluting's
/// `flute_depth`). None where there is no one depth: V-Carve's Fill works each shape's depth
/// out from its width (its `depth` is the Groove depth of the other carves, hidden), and the
/// 3D forms keep theirs elsewhere.
pub(super) fn cut_depth(params: &Value) -> Option<f64> {
    if params["place"] == "fill" {
        return None;
    }
    params["depth"]
        .as_f64()
        .or_else(|| params["flute_depth"].as_f64())
        .filter(|d| *d > 0.0)
}

/// The deepest a bit cuts in one pass, which no gap between passes may be more than: its
/// pass depth (none for a bit without one).
pub(super) fn most_gap(tool: &Tool) -> f64 {
    if tool.pass_depth > 0.0 {
        tool.pass_depth
    } else {
        f64::INFINITY
    }
}

/// The passes either side of pass `i` of `above` (the passes over the cut `depth`, top
/// down): the top, or the cut depth, where it has none.
fn neighbours(above: &[f64], i: usize, depth: f64) -> (f64, f64) {
    let over = if i == 0 { 0.0 } else { above[i - 1] };
    let under = above.get(i + 1).copied().unwrap_or(depth);
    (over, under)
}

/// Where pass `i` of `above`, dragged to `to`, stops: between its neighbours, leaving no gap
/// deeper than `most`.
pub(super) fn dragged_to(above: &[f64], i: usize, to: f64, depth: f64, most: f64) -> f64 {
    let (over, under) = neighbours(above, i, depth);
    let low = over.max(under - most);
    let high = under.min(over + most);
    if low > high {
        return to.clamp(over, under);
    }
    to.clamp(low, high)
}

/// Whether pass `i` of `above` can come out: the gap it leaves is one the bit can cut.
pub(super) fn removable(above: &[f64], i: usize, depth: f64, most: f64) -> bool {
    let (over, under) = neighbours(above, i, depth);
    under - over <= most + 1e-6
}

/// The fewest even passes a cut `depth` takes, none deeper than `most`.
pub(super) fn fewest(depth: f64, most: f64) -> usize {
    if !most.is_finite() || most <= 0.0 {
        return 1;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a small count"
    )]
    let count = ((depth / most) - 1e-6).ceil().max(1.0) as usize;
    count
}

/// The deepest gap of `depths` (top down, the cut depth last), from the top.
pub(super) fn deepest_gap(depths: &[f64]) -> f64 {
    let mut over = 0.0;
    let mut deepest: f64 = 0.0;
    for &d in depths {
        deepest = deepest.max(d - over);
        over = d;
    }
    deepest
}

/// The window's inside: the picture of the passes beside the ways to set them.
fn editor(ui: &mut egui::Ui, tool: &mut Tool, depth: f64, units: Units, even: bool) {
    let (per, unit) = form::shown_in("mm", units).unwrap_or((1.0, "mm"));
    let show = |mm: f64| format!("{} {unit}", trimmed(mm / per));
    let depths: Vec<f64> = tool.pass_depths(depth).iter().map(|z| -z).collect();
    let most = most_gap(tool);
    ui.label(tr!(
        "passes-depth-in-passes",
        depth = show(depth),
        count = depths.len()
    ));
    if most.is_finite() {
        ui.weak(tr!("passes-most-a-pass", most = show(most)));
        if deepest_gap(&depths) > most + 1e-6 {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                tr!(
                    "passes-gap-too-deep",
                    gap = show(deepest_gap(&depths)),
                    most = show(most)
                ),
            );
        }
    }
    ui.horizontal(|ui| {
        if let Some(set) = picture(ui, &depths, depth, most, &show) {
            tool.passes = set;
            tool.last_pass = 0.0;
        }
        ui.vertical(|ui| controls(ui, tool, depth, &depths, (per, unit), even));
    });
    ui.weak(tr!("passes-click-the-picture-to-add"));
}

/// The material from its top to the cut depth, each pass a line across it with its depth,
/// the last (the cut depth) heavier. The passes above the last as they are after a click
/// or drag, when one changed them.
fn picture(
    ui: &mut egui::Ui,
    depths: &[f64],
    depth: f64,
    most: f64,
    show: &dyn Fn(f64) -> String,
) -> Option<Vec<f64>> {
    let row = ui.spacing().interact_size.y;
    let gap = ui.spacing().item_spacing.x;
    let grab = ui.style().interaction.resize_grab_radius_side;
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(row * 7.0, row * 12.0),
        egui::Sense::click_and_drag(),
    );
    // the material over the left half, a row free above and below it
    let block = egui::Rect::from_min_max(
        rect.min + egui::vec2(0.0, row),
        egui::pos2(rect.center().x, rect.bottom() - row),
    );
    #[expect(clippy::cast_possible_truncation, reason = "a place on the screen")]
    let y_of = |d: f64| block.top() + (d / depth) as f32 * block.height();
    let d_of = |y: f32| (f64::from((y - block.top()) / block.height()) * depth).clamp(0.0, depth);
    let visuals = ui.visuals().clone();
    let painter = ui.painter_at(rect);
    painter.rect(
        block,
        0.0,
        visuals.widgets.inactive.weak_bg_fill,
        visuals.widgets.noninteractive.fg_stroke,
        egui::StrokeKind::Inside,
    );
    let font = egui::TextStyle::Small.resolve(ui.style());
    let label = |y: f32, text: String, colour: egui::Color32| {
        painter.text(
            egui::pos2(block.right() + gap, y),
            egui::Align2::LEFT_CENTER,
            text,
            font.clone(),
            colour,
        );
    };
    label(
        block.top(),
        tr!("passes-top").to_owned(),
        visuals.weak_text_color(),
    );
    let last = depths.len().saturating_sub(1);
    for (i, &d) in depths.iter().enumerate() {
        let (stroke, colour) = if i == last {
            (
                egui::Stroke::new(grab / 2.0, visuals.warn_fg_color),
                visuals.warn_fg_color,
            )
        } else {
            (
                egui::Stroke::new(grab / 3.0, visuals.selection.bg_fill),
                visuals.text_color(),
            )
        };
        painter.hline(block.x_range(), y_of(d), stroke);
        label(y_of(d), show(d), colour);
    }
    // where a click would put a pass
    if let Some(at) = response.hover_pos() {
        painter.hline(
            block.x_range(),
            at.y,
            visuals.widgets.noninteractive.bg_stroke,
        );
    }
    let above = &depths[..last];
    let near = |y: f32| above.iter().position(|&d| (y_of(d) - y).abs() <= grab);
    let response = why_kept(response, above, depth, most, show, &y_of, grab);
    let held = response.id.with("held");
    let at = response.interact_pointer_pos()?;
    let mut set = above.to_vec();
    if response.drag_started() {
        ui.data_mut(|d| d.insert_temp(held, near(at.y)));
    }
    if response.dragged() {
        let i = ui.data(|d| d.get_temp::<Option<usize>>(held)).flatten()?;
        set[i] = dragged_to(above, i, d_of(at.y), depth, most);
    } else if response.clicked() {
        match near(at.y) {
            Some(i) if removable(above, i, depth, most) => {
                set.remove(i);
            }
            Some(_) => return None,
            None => set.push(d_of(at.y)),
        }
    } else {
        return None;
    }
    set.retain(|&d| d > 0.0 && d < depth);
    if set.is_empty() {
        set.push(depth); // one pass, straight to the cut depth
    }
    Some(set)
}

/// `response` (the picture's) saying why the pass pointed at cannot come out, if it cannot:
/// the gap it would leave is deeper than the bit's pass `most`. `y_of` places a depth; a pass `grab` from the pointer is the one pointed at.
fn why_kept(
    response: egui::Response,
    above: &[f64],
    depth: f64,
    most: f64,
    show: &dyn Fn(f64) -> String,
    y_of: &dyn Fn(f64) -> f32,
    grab: f32,
) -> egui::Response {
    let kept = response
        .hover_pos()
        .and_then(|at| above.iter().position(|&d| (y_of(d) - at.y).abs() <= grab))
        .filter(|&i| !removable(above, i, depth, most));
    match kept {
        Some(i) => {
            let (over, under) = neighbours(above, i, depth);
            response.on_hover_hint(tr!(
                "passes-cannot-take-out",
                gap = show(under - over),
                most = show(most)
            ))
        }
        None => response,
    }
}

/// `count` passes spread evenly down a cut `depth`, the last at it.
pub(super) fn spread(depth: f64, count: usize) -> Vec<f64> {
    #[expect(clippy::cast_precision_loss, reason = "a small count")]
    let step = depth / count.max(1) as f64;
    #[expect(clippy::cast_precision_loss, reason = "a small count")]
    let set = (1..=count.max(1)).map(|i| step * i as f64).collect();
    set
}

/// Sets `tool`'s own pass depth to `step` (no deeper than the bit cuts, `most`), its passes
/// then at it: `even` for even passes no deeper than it, else exactly at it with a shorter
/// last pass. Passes set by hand give way to it; a thin last pass stays.
pub(super) fn set_step(tool: &mut Tool, step: f64, most: f64, even: bool) {
    tool.step = step.min(most).max(0.0);
    tool.step_even = even;
    tool.passes.clear();
}

/// The Passes box, always the passes there are, and the Pass Depth box beside it, linked;
/// Spread Evenly, a last pass thickness, and back to the bit's own pass depth.
fn controls(
    ui: &mut egui::Ui,
    tool: &mut Tool,
    depth: f64,
    depths: &[f64],
    (per, unit): (f64, &str),
    even: bool,
) {
    let most = most_gap(tool);
    // no fewer than the bit can cut the depth in
    let fewest = fewest(depth, most).min(100);
    let count = depths.len();
    let mut wanted = count.max(1);
    egui::Grid::new("edit_passes_boxes").show(ui, |ui| {
        ui.label(tr!("passes-passes"));
        let typed = ui
            .add(
                Number::new(&mut wanted)
                    .range(fewest..=100)
                    .name(tr!("passes-passes")),
            )
            .on_hover_hint(tr!("passes-fewest", count = fewest));
        if typed.changed() && wanted != count {
            tool.passes = spread(depth, wanted);
            tool.last_pass = 0.0;
        }
        ui.end_row();
        // the toolpath's own pass depth as typed, else the deepest pass there is
        let by_hand = !tool.passes.is_empty();
        let uneven = by_hand && !even_gaps(depths);
        ui.label(tr!("passes-pass-depth"));
        let mut shown = shown_step(tool, depths) / per;
        let top = if most.is_finite() { most } else { depth };
        let typed = ui
            .add(
                Number::new(&mut shown)
                    .range(0.01 / per..=top / per)
                    .speed(0.01)
                    .suffix(format!(" {unit}"))
                    .name(tr!("passes-pass-depth")),
            )
            .on_hover_hint(tr!("passes-pass-depth-hint"));
        if typed.changed() {
            set_step(tool, shown * per, most, even);
        }
        if uneven {
            ui.weak(tr!("passes-uneven"));
        }
        ui.end_row();
    });
    if ui
        .button(tr!("passes-spread-evenly"))
        .on_hover_hint(tr!("passes-that-many-passes-each-as"))
        .clicked()
    {
        tool.passes = spread(depth, count.max(fewest));
        tool.last_pass = 0.0;
    }
    ui.separator();
    let mut thin = tool.last_pass > 0.0;
    if ui
        .checkbox(&mut thin, tr!("passes-last-pass-thickness"))
        .on_hover_hint(tr!("passes-a-thin-last-pass-for"))
        .changed()
    {
        tool.passes.clear();
        tool.last_pass = if thin {
            (depth / 10.0).min(tool.per_pass())
        } else {
            0.0
        };
    }
    if thin {
        let mut shown = tool.last_pass / per;
        if ui
            .add(
                Number::new(&mut shown)
                    .range(0.0..=depth.min(most) / per)
                    .speed(0.01)
                    .suffix(format!(" {unit}"))
                    .name(tr!("passes-last-pass-thickness")),
            )
            .changed()
        {
            tool.passes.clear();
            tool.last_pass = shown * per;
        }
    }
    ui.separator();
    if ui
        .add_enabled(
            !tool.passes.is_empty() || tool.last_pass > 0.0 || tool.step > 0.0,
            egui::Button::new(tr!("passes-from-pass-depth")),
        )
        .on_hover_hint(tr!("passes-even-passes-no-deeper-than"))
        .clicked()
    {
        tool.passes.clear();
        tool.last_pass = 0.0;
        tool.step = 0.0;
        tool.step_even = false;
    }
}

/// Gives `to` (a bit picked in place of `from`) the pass depth Edit Passes set on `from`,
/// where `to` can cut that deep in one pass. False when it could not, and so was dropped for
/// `to`'s own pass depth.
pub(super) fn keep_step(from: &Tool, to: &mut Tool) -> bool {
    if from.step <= 0.0 {
        return true;
    }
    if from.step > most_gap(to) + 1e-6 {
        return false;
    }
    to.step = from.step;
    to.step_even = from.step_even;
    true
}

/// What the Pass Depth box shows: the toolpath's own pass depth as typed, unless passes
/// set by hand took its place, else the deepest pass of `depths`.
pub(super) fn shown_step(tool: &Tool, depths: &[f64]) -> f64 {
    if tool.step > 0.0 && tool.passes.is_empty() {
        tool.step
    } else {
        deepest_gap(depths)
    }
}

/// Whether every pass of `depths` (top down, the cut depth last) goes as deep as the next,
/// a shorter last pass left over allowed.
pub(super) fn even_gaps(depths: &[f64]) -> bool {
    let mut over = 0.0;
    let gaps: Vec<f64> = depths
        .iter()
        .map(|&d| {
            let gap = d - over;
            over = d;
            gap
        })
        .collect();
    let Some((&first, rest)) = gaps.split_first() else {
        return true;
    };
    let (last, middle) = rest.split_last().map_or((first, &[][..]), |(l, m)| (*l, m));
    middle.iter().all(|g| (g - first).abs() < 1e-3) && last <= first + 1e-3
}

#[cfg(test)]
mod tests;
