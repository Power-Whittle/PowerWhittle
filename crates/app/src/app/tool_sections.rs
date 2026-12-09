//! A toolpath form's Tool, Clearing, Selector and Rest sections.

use super::surfacing::NOT_A_SURFACING_BIT;
use super::{
    HoverHint, Tool, ToolDatabase, Units, Value, egui, form, passes, reach, surfacing, tabs, tr,
};

/// What a toolpath form's Tool section asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ToolAsk {
    /// Select…: the Bit Library to pick the tool in, opened on this one.
    Select,
    /// Edit…: the Bit Library to change this tool in.
    Edit,
    /// Use the Bit Library's: the Bit Library's bit of the same name, in place of the
    /// toolpath's own copy of another shape.
    UseLibrary,
}

/// What a form says when its bit, as the job keeps it, is not the Bit Library's bit of the
/// same name (edited since, or another computer's): how they differ, and a button to use
/// the library's. Whether it was pressed.
fn not_the_library_bit(
    ui: &mut egui::Ui,
    tool: &Tool,
    listed: &Tool,
    units: powerwhittle_core::document::Units,
) -> bool {
    let differences = tool.shape_differences(listed, units);
    if differences.is_empty() {
        return false;
    }
    let said: Vec<String> = differences
        .iter()
        .map(|d| match d.split_once(" here, ") {
            Some((ours, theirs)) => tr!("tool-shape-difference", ours = ours, theirs = theirs),
            None => d.clone(),
        })
        .collect();
    ui.colored_label(
        ui.visuals().warn_fg_color,
        tr!("tool-not-the-library-bit", differences = said.join("; ")),
    );
    ui.button(tr!("tool-use-library"))
        .on_hover_hint(tr!("tool-use-library.tooltip"))
        .clicked()
}

/// What a drag knife form says of its tool, in place of a bit's size and pass: a knife
/// has no flutes; it presses into the top by a share of its spring travel.
pub(crate) const KNIFE_LINE: &str = "Drag knife: zero Z with the blade tip touching the \
                                     material. It presses in by the Pressure, a share of the \
                                     Spring Travel, so no flute length is needed";

/// A toolpath form's tool, kept short: its name (with its tool changer holder), its size and
/// pass in one line, Select… to pick it in the Bit Library (where the tool changer's
/// holders are too, and every setting) and Edit… to change it there. What was asked for.
/// `laser`: the form is a laser toolpath's, whose tool is a laser.
pub(super) fn tool_picker(
    ui: &mut egui::Ui,
    id: &str,
    laser: bool,
    top: &Value,
    tools: &ToolDatabase,
    slots: &[Option<String>],
    units: powerwhittle_core::document::Units,
) -> Option<ToolAsk> {
    let tool = &top["tool"];
    let current = tool["name"].as_str().unwrap_or_default();
    let picked = serde_json::from_value::<Tool>(tool.clone())
        .ok()
        .filter(|_| !current.is_empty());
    let mut use_library = false;
    match &picked {
        Some(tool) => {
            // The Passes: how many the cut depth takes, as set in Edit Passes
            #[expect(clippy::cast_precision_loss, reason = "a small count")]
            let passes = passes::cut_depth(top)
                .filter(|_| tool.pass_depth > 0.0)
                .map(|depth| tool.pass_depths(depth).len() as f64);
            // the bit's own shape beside its name; a drag knife's blade has none to draw
            let knife = id == powerwhittle_core::drag_knife::STRATEGY;
            // the name and sizes stand beside the picture, not under it
            ui.horizontal(|ui| {
                if !knife {
                    bit_picture(ui, tool, rows(ui, PICTURE_ROWS), units);
                }
                ui.vertical(|ui| {
                    bit_name(ui, &held_name(current, slots));
                    if knife {
                        ui.label(t!(KNIFE_LINE));
                    } else if laser && tool.is_laser() {
                        // a laser from before lasers were a tool type reads as the laser it is
                        let laser = Tool {
                            shape: powerwhittle_core::toolpath::ToolShape::Laser,
                            ..tool.clone()
                        };
                        ui.label(tool_line(&laser, None, units));
                    } else {
                        ui.label(tool_line(tool, passes, units));
                    }
                });
            });
            if surfacing::wants_surfacing_bit(top, tool) {
                ui.weak(t!(NOT_A_SURFACING_BIT));
            }
            match tools.get(current) {
                None => {
                    ui.colored_label(
                        ui.visuals().warn_fg_color,
                        t!("Not in the Bit Library: Select… one, or add it there"),
                    );
                }
                Some(listed) => use_library = not_the_library_bit(ui, tool, listed, units),
            }
        }
        None => {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                t!("No bit picked yet: Select… one"),
            );
        }
    }
    ui.horizontal(|ui| {
        let select = ui.button(tr!("tool-select"));
        crate::marks::note(ui, "button:Select…", select.rect);
        let select = select
            .on_hover_hint(tr!(if laser {
                "tool-select.tooltip-laser"
            } else {
                "tool-select.tooltip"
            }))
            .clicked();
        let edit = ui
            .button(tr!("tool-edit"))
            .on_hover_hint(tr!("tool-edit.tooltip"))
            .clicked();
        if select {
            Some(ToolAsk::Select)
        } else {
            edit.then_some(ToolAsk::Edit)
        }
    })
    .inner
    .or(use_library.then_some(ToolAsk::UseLibrary))
}

/// How tall the picture of a form's bit is, beside its name and sizes, in rows of the
/// theme's interactive height (so it follows the text size).
const PICTURE_ROWS: f32 = 2.7;
/// How tall a listed bit's picture is (clearing bits, 3D Finishing's bits), in rows.
const LISTED_PICTURE_ROWS: f32 = 1.8;

/// `n` rows of the theme's interactive height.
fn rows(ui: &egui::Ui, n: f32) -> f32 {
    n * ui.spacing().interact_size.y
}
/// How tall a bit's picture is while the pointer is on it.
const HOVERED_PICTURE_HEIGHT: f32 = 200.0;

/// `tool` drawn `height` tall, to scale, as the Bit Library's Tool Shape card draws it: so a
/// beginner sees an end mill, a ball nose or a V-bit, not only its name. Pointing at it
/// shows it bigger, with its sizes. Nothing for a laser.
pub(super) fn bit_picture(
    ui: &mut egui::Ui,
    tool: &Tool,
    height: f32,
    units: powerwhittle_core::document::Units,
) {
    let Some(shown) = powerwhittle_tool_database::profile::picture(ui, tool, height) else {
        return;
    };
    crate::marks::note(ui, "bit-picture", shown.rect);
    shown.on_hover_ui(|ui| {
        powerwhittle_tool_database::profile::picture(ui, tool, HOVERED_PICTURE_HEIGHT);
        ui.label(tool_line(tool, None, units));
        let length = |mm: f64| format!("{} {}", trimmed(mm / units.per()), units.suffix());
        if let Some(flutes) = tool.known_flute_length() {
            ui.label(tr!("tool-picture-flutes", length = length(flutes)));
        }
        if tool.shank_diameter > 0.0 {
            ui.label(tr!(
                "tool-picture-shank",
                diameter = length(tool.shank_diameter)
            ));
        }
        ui.weak(tr!("tool-picture-key"));
    });
}

/// Which tool of a list a pick is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ListSlot {
    /// One more.
    New,
    /// In place of this one.
    At(usize),
}

/// Whether a toolpath form shows Rest Machining: every toolpath that cuts with a tool can
/// rest machine after the tools that cut before it, except 3D Finishing (its own, as `after`)
/// and a form with clearing bits, which does that with them (an older job's list still
/// shows, so it can be changed).
pub(super) fn shows_rest(params: &Value) -> bool {
    params.get("after").is_none()
        && (params.get("clearance_tools").is_none()
            || powerwhittle_core::rest::Rest::of(params).is_some())
}

/// What a form's list of tools asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ListAsk {
    /// Select Bit, for a tool of the list.
    Select(ListSlot),
    /// The Bit Library to change this tool in.
    Edit(String),
    /// Suggest: the quickest clearing bits from the user's own tools.
    Suggest,
}

/// A form's lists of tools, each picked in Select Bit as the form's own tool is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ToolList {
    /// The clearing bits (`clearance_tools`), largest first.
    Clearing,
    /// The form's tools, in the order they cut (3D Finishing's `tools`).
    Tools,
    /// Rest Machining's earlier tools (`rest.after`).
    Rest,
    /// The bits that finished before a 3D Pencil toolpath (`bits_before`).
    Before,
}

impl ToolList {
    /// The list a form's `key` holds, for a list drawn by [`tools_section`].
    pub(super) fn of_key(key: &str) -> Self {
        match key {
            "bits_before" => Self::Before,
            _ => Self::Tools,
        }
    }
}

/// What Select Bit picks for, other than the open form's own tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PickFor {
    /// A tool of one of the open form's lists.
    Listed(ToolList, ListSlot),
    /// The active machine's tool changer holder (counted from 1).
    Holder(usize),
    /// The Materials Library's Add Tool: the bit gets feeds for its material or class.
    Material,
}

/// A form's clearing bits (`clearance_tools`): off, the form's tool cuts it all; on, bigger
/// bits cut first, largest first, each picked with Select… in the Bit Library, and the
/// form's tool cuts only what they left. `finishing_smallest` (Pocket) wants each bigger than
/// the form's tool; V-Carve's V-bit follows end mills of any size. Whether the list changed,
/// and what was asked for.
pub(super) fn clearing_section(
    ui: &mut egui::Ui,
    params: &mut Value,
    slots: &[Option<String>],
    finishing_smallest: bool,
    suggested: Option<&str>,
    units: powerwhittle_core::document::Units,
) -> (bool, Option<ListAsk>) {
    if !params["clearance_tools"].is_array() {
        params["clearance_tools"] = Value::Array(vec![]);
    }
    let finishing: Option<Tool> = serde_json::from_value(params["tool"].clone()).ok();
    let mut list: Vec<Tool> =
        serde_json::from_value(params["clearance_tools"].clone()).unwrap_or_default();
    let (mut changed, mut ask) = (false, None);
    ui.group(|ui| {
        ui.set_width(ui.available_width());
        let mut on = !list.is_empty();
        let (label, hint, about) = if finishing_smallest {
            (
                t!("Clear with bigger bits first"),
                t!(
                    "Bigger bits take out most of the material first, so the Tool above only \
                 cuts what they could not reach: quicker, and easier on a small bit"
                ),
                t!("Biggest first. The Tool above finishes: it cuts only what these left."),
            )
        } else {
            (
                t!("Clear the flat bottom with end mills first"),
                t!(
                    "End mills clear the flat bottom first, so the V-bit only carves the slopes \
                 and what they could not reach"
                ),
                t!("Biggest first. The V-bit finishes: it carves only what these left."),
            )
        };
        if ui.checkbox(&mut on, label).on_hover_hint(hint).changed() {
            if on {
                ask = Some(ListAsk::Select(ListSlot::New));
            } else {
                list.clear();
                changed = true;
            }
        }
        // Pocket: the quickest bits from the user's own, tool changer bits first
        if finishing_smallest
            && finishing.is_some()
            && ui
                .button(tr!("clearing-suggest"))
                .on_hover_hint(tr!("clearing-suggest.tooltip"))
                .clicked()
        {
            ask = Some(ListAsk::Suggest);
        }
        if let Some(note) = suggested {
            ui.weak(note);
        }
        if list.is_empty() {
            return;
        }
        ui.weak(about);
        let depth = params["depth"].as_f64().filter(|d| *d > 0.0);
        let mut remove = None;
        for (i, tool) in list.iter().enumerate() {
            match ui
                .push_id(("clearing", i), |ui| {
                    clearing_bit(ui, i, tool, slots, depth, units)
                })
                .inner
            {
                Some(BitAsk::List(asked)) => ask = Some(asked),
                Some(BitAsk::Remove) => remove = Some(i),
                None => {}
            }
        }
        if let Some(i) = remove {
            list.remove(i);
            changed = true;
        }
        if ui
            .button(tr!("clearing-add-smaller"))
            .on_hover_hint(tr!("clearing-add-smaller.tooltip"))
            .clicked()
        {
            ask = Some(ListAsk::Select(ListSlot::New));
        }
        if let Some(finishing) = &finishing
            && let Err(e) =
                powerwhittle_core::rest::check_clearing(finishing, &list, finishing_smallest)
        {
            ui.colored_label(ui.visuals().error_fg_color, e.to_string());
        }
    });
    if changed {
        params["clearance_tools"] = serde_json::to_value(&list).expect("tools serialize");
    }
    (changed, ask)
}

/// What a clearing bit's own buttons ask for.
pub(super) enum BitAsk {
    List(ListAsk),
    Remove,
}

/// The `i`th clearing bit: its name (with its holder), one line, whether it reaches `depth`,
/// and Select…, Edit… and Remove.
pub(super) fn clearing_bit(
    ui: &mut egui::Ui,
    i: usize,
    tool: &Tool,
    slots: &[Option<String>],
    depth: Option<f64>,
    units: powerwhittle_core::document::Units,
) -> Option<BitAsk> {
    ui.horizontal(|ui| {
        bit_picture(ui, tool, rows(ui, LISTED_PICTURE_ROWS), units);
        bit_name(ui, &held_name(&tool.name, slots));
    });
    ui.label(tool_line(tool, None, units));
    // can this bit reach the depth? the same line the form's own Tool has
    if let Some(line) = powerwhittle_core::reach::form_line(tool, depth, None, units) {
        reach::show(ui, &line);
    }
    ui.horizontal(|ui| {
        if ui
            .button(tr!("tool-select"))
            .on_hover_hint(tr!("tool-select.tooltip-another-bit"))
            .clicked()
        {
            return Some(BitAsk::List(ListAsk::Select(ListSlot::At(i))));
        }
        if ui
            .button(tr!("tool-edit"))
            .on_hover_hint(tr!("tool-edit.tooltip-bit"))
            .clicked()
        {
            return Some(BitAsk::List(ListAsk::Edit(tool.name.clone())));
        }
        ui.small_button("×")
            .on_hover_hint(tr!("clearing-remove-bit"))
            .clicked()
            .then_some(BitAsk::Remove)
    })
    .inner
}

/// `params`' list `which` with `tool` put `at` its slot: clearing bits kept largest first,
/// the others in the order they were picked.
pub(super) fn put_listed(params: &mut Value, which: ToolList, at: ListSlot, tool: &Tool) {
    let list = match which {
        ToolList::Clearing => &mut params["clearance_tools"],
        ToolList::Tools => &mut params["tools"],
        ToolList::Before => &mut params["bits_before"],
        ToolList::Rest => {
            if !params["rest"].is_object() {
                params["rest"] = serde_json::to_value(powerwhittle_core::rest::Rest::default())
                    .expect("rest settings serialise");
            }
            &mut params["rest"]["after"]
        }
    };
    let mut tools: Vec<Tool> = serde_json::from_value(list.clone()).unwrap_or_default();
    match at {
        ListSlot::At(i) if i < tools.len() => tools[i] = tool.clone(),
        _ => tools.push(tool.clone()),
    }
    if which == ToolList::Clearing {
        tools.sort_by(|a, b| b.diameter.total_cmp(&a.diameter));
    }
    *list = serde_json::to_value(&tools).expect("tools serialize");
}

/// The form tool's name as the tool changer has it: `T3  name` when loaded in holder 3.
/// How wide a bit's name may be in a form, in rows of the theme's interactive height: a
/// name past it (a whole catalogue listing) is cut with "…" and shown whole on hover, so the
/// form never widens for it.
pub(super) const BIT_NAME_ROWS: f32 = 14.0;

/// A bit's name in a form, in bold on one line, at most [`BIT_NAME_ROWS`] wide.
pub(super) fn bit_name(ui: &mut egui::Ui, name: &str) -> egui::Response {
    let most = ui.spacing().interact_size.y * BIT_NAME_ROWS;
    ui.scope(|ui| {
        ui.set_max_width(most.min(ui.available_width()));
        // a name cut short shows whole on hover (egui's own, for a cut label)
        ui.add(
            egui::Label::new(egui::RichText::new(name).strong())
                .truncate()
                .show_tooltip_when_elided(true),
        )
    })
    .inner
}

pub(super) fn held_name(name: &str, slots: &[Option<String>]) -> String {
    match slots.iter().position(|s| s.as_deref() == Some(name)) {
        Some(i) => format!("T{}  {name}", i + 1),
        None => name.to_owned(),
    }
}

/// A tool in one line for its form: how wide, its angle or tip if it has one, how deep a
/// pass, and how many passes the cut takes (`passes`, when known). Lengths in the job's
/// `units`: a tool keeps its own units in the Bit Library, but a toolpath shows it in the
/// job's.
pub(super) fn tool_line(
    tool: &Tool,
    passes: Option<f64>,
    units: powerwhittle_core::document::Units,
) -> String {
    use powerwhittle_core::toolpath::ToolShape;
    let length = |mm: f64| format!("{} {}", trimmed(mm / units.per()), units.suffix());
    let across = length(tool.diameter);
    // a laser burns: its kerf and how fast it moves, no pass
    if tool.shape == ToolShape::Laser {
        return format!(
            "Laser, {across} kerf, {} {}/min",
            trimmed(tool.feed_rate / units.per()),
            units.suffix()
        );
    }
    let line = match tool.shape {
        ToolShape::EndMill => format!("{across} end mill"),
        ToolShape::BallNose => format!("{across} ball nose"),
        ToolShape::VBit => format!("{}° V-bit, {across} across", trimmed(tool.angle)),
        ToolShape::RadiusedEndMill => {
            format!("{across} end mill, {} tip radius", length(tool.tip_radius))
        }
        ToolShape::ThreadMill => format!("{across} thread mill"),
        ToolShape::FormTool => format!("{across} form bit"),
        ToolShape::SurfacingBit => format!("{across} surfacing bit"),
        ToolShape::Laser => unreachable!("said above"),
    };
    let pass = length(tool.per_pass());
    let line = format!("{line}, {pass} a pass");
    match passes {
        Some(passes) => {
            let s = if (passes - 1.0).abs() < f64::EPSILON {
                ""
            } else {
                "es"
            };
            format!("{line}, {} pass{s}", trimmed(passes))
        }
        None => line,
    }
}

/// A list of tools (a set of finishing tools, rest machining's earlier tools), each as the
/// form's own tool is shown: its name (with its tool changer holder) and size in one line,
/// Select… to pick another in the Bit Library, Edit… to change it there, and × to remove
/// it; Add a tool… picks one more. `empty` is said while there are none. Whether it changed
/// (a removal), and what was asked for.
pub(super) fn tool_list(
    ui: &mut egui::Ui,
    key: &str,
    list: &mut Value,
    tools: &ToolDatabase,
    slots: &[Option<String>],
    empty: &str,
    units: powerwhittle_core::document::Units,
) -> (bool, Option<ListAsk>) {
    let mut items: Vec<Tool> = serde_json::from_value(list.clone()).unwrap_or_default();
    let (mut ask, mut remove) = (None, None);
    if items.is_empty() {
        ui.weak(empty);
    }
    for (i, tool) in items.iter().enumerate() {
        ui.push_id((key, i), |ui| {
            ui.horizontal(|ui| {
                bit_picture(ui, tool, rows(ui, LISTED_PICTURE_ROWS), units);
                bit_name(ui, &held_name(&tool.name, slots));
            });
            ui.label(tool_line(tool, None, units));
            if tools.get(&tool.name).is_none() {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    t!("Not in the Bit Library: Select… one, or add it there"),
                );
            }
            ui.horizontal(|ui| {
                if ui
                    .button(tr!("tool-select"))
                    .on_hover_hint(tr!("tool-select.tooltip-another"))
                    .clicked()
                {
                    ask = Some(ListAsk::Select(ListSlot::At(i)));
                }
                if ui
                    .button(tr!("tool-edit"))
                    .on_hover_hint(tr!("tool-edit.tooltip"))
                    .clicked()
                {
                    ask = Some(ListAsk::Edit(tool.name.clone()));
                }
                if ui
                    .small_button("×")
                    .on_hover_hint(tr!("tool-list-remove"))
                    .clicked()
                {
                    remove = Some(i);
                }
            });
        });
    }
    if ui
        .push_id((key, "add"), |ui| {
            ui.button(tr!("tool-list-add"))
                .on_hover_hint(tr!("tool-list-add.tooltip"))
        })
        .inner
        .clicked()
    {
        ask = Some(ListAsk::Select(ListSlot::New));
    }
    let changed = remove.is_some();
    if let Some(i) = remove {
        items.remove(i);
        *list = serde_json::to_value(&items).expect("tools serialize");
    }
    (changed, ask)
}

/// A form's own list of tools (3D Finishing's `tools`, in the order they cut), under its
/// heading: see [`tool_list`].
pub(super) fn tools_section(
    ui: &mut egui::Ui,
    key: &str,
    params: &mut Value,
    tools: &ToolDatabase,
    slots: &[Option<String>],
    units: powerwhittle_core::document::Units,
) -> (bool, Option<ListAsk>) {
    ui.group(|ui| {
        ui.set_width(ui.available_width());
        let (heading, empty) = match ToolList::of_key(key) {
            ToolList::Before => (
                t!("Bits that finished before"),
                t!(
                    "None: the pencil bit runs along every valley. Add the bit your 3D Finishing \
                 toolpath used, to cut only what it left"
                ),
            ),
            _ => (t!("Tools"), t!("No bit picked yet: Add a bit… to pick one")),
        };
        ui.strong(heading);
        tool_list(ui, key, &mut params[key], tools, slots, &empty, units)
    })
    .inner
}

/// A length kept in millimetres as the form shows it: in `units`, to three places at most,
/// with its unit (`3.175 mm`, `0.125 in`).
pub(super) fn shown_length(mm: f64, units: Units) -> String {
    format!("{} {}", trimmed(mm / units.per()), units.suffix())
}

/// A Vector Selector's which circles: all, the bit's size (shown, following the bit), or one
/// size typed, each size with its tolerance.
fn circles_choice(
    ui: &mut egui::Ui,
    selector: &mut powerwhittle_core::selector::Selector,
    units: Units,
) {
    use powerwhittle_core::selector::Circles;
    ui.radio_value(
        &mut selector.circles,
        Circles::SelectAllCircles,
        tr!("selector-all-circles"),
    );
    ui.horizontal(|ui| {
        ui.radio_value(
            &mut selector.circles,
            Circles::MatchingBit,
            tr!("selector-circles-of-bit"),
        )
        .on_hover_hint(tr!("selector-circles-of-bit.tooltip"));
        ui.weak(selector.bit_diameter.map_or_else(
            || tr!("selector-no-bit"),
            |d| tr!("selector-bit-size", size = shown_length(d, units)),
        ));
    });
    ui.radio_value(
        &mut selector.circles,
        Circles::SelectCirclesMatching,
        tr!("selector-circles-of-diameter"),
    );
    if selector.circles == Circles::MatchingBit {
        ui.horizontal(|ui| {
            ui.label(tr!("selector-tolerance"))
                .on_hover_hint(tr!("selector-tolerance.tooltip"));
            tabs::length(
                ui,
                &tr!("selector-tolerance"),
                &mut selector.tolerance,
                units,
            );
        });
    }
    if selector.circles == Circles::SelectCirclesMatching {
        egui::Grid::new("circle_size")
            .num_columns(2)
            .show(ui, |ui| {
                ui.label(tr!("selector-diameter"));
                tabs::length(ui, &tr!("selector-diameter"), &mut selector.diameter, units);
                ui.end_row();
                ui.label(tr!("selector-tolerance"))
                    .on_hover_hint(tr!("selector-tolerance.tooltip"));
                tabs::length(
                    ui,
                    &tr!("selector-tolerance"),
                    &mut selector.tolerance,
                    units,
                );
                ui.end_row();
            });
    }
}

/// A toolpath selector's Only vectors at a Z: the tick, and the two heights between which a
/// vector's Z must be, both included.
fn z_filter(ui: &mut egui::Ui, selector: &mut powerwhittle_core::selector::Selector, units: Units) {
    ui.checkbox(&mut selector.by_z, tr!("selector-by-z"))
        .on_hover_hint(tr!("selector-by-z.tooltip"));
    if !selector.by_z {
        return;
    }
    let per = units.per();
    ui.indent("by_z", |ui| {
        ui.horizontal(|ui| {
            for (value, label) in [
                (&mut selector.z_from, tr!("selector-z-from")),
                (&mut selector.z_to, tr!("selector-z-to")),
            ] {
                ui.label(label.clone());
                let mut shown = *value / per;
                if ui
                    .add(
                        powerwhittle_bug_report::number::Number::new(&mut shown)
                            .name(label)
                            .range(-1000.0 / per..=1000.0 / per)
                            .speed(0.1 / per)
                            .suffix(format!(" {}", units.suffix())),
                    )
                    .changed()
                {
                    *value = shown * per;
                }
            }
        });
    });
}

/// A toolpath selector's Cut depth from the vectors' Z: the tick, its offset, and the depth
/// it gives (or, orange, that none of the vectors has a Z, so the depth typed stands).
fn depth_from_z(
    ui: &mut egui::Ui,
    selector: &mut powerwhittle_core::selector::Selector,
    doc: &powerwhittle_core::document::Document,
    units: Units,
) {
    ui.checkbox(&mut selector.depth_from_z, tr!("selector-depth-from-z"))
        .on_hover_hint(tr!("selector-depth-from-z.tooltip"));
    if !selector.depth_from_z {
        return;
    }
    ui.indent("depth_from_z", |ui| {
        ui.horizontal(|ui| {
            ui.label(tr!("selector-z-offset"))
                .on_hover_hint(tr!("selector-z-offset.tooltip"));
            let per = units.per();
            let mut shown = selector.z_offset / per;
            if ui
                .add(
                    powerwhittle_bug_report::number::Number::new(&mut shown)
                        .name(tr!("selector-z-offset"))
                        .range(-1000.0 / per..=1000.0 / per)
                        .speed(0.1 / per)
                        .suffix(format!(" {}", units.suffix())),
                )
                .changed()
            {
                selector.z_offset = shown * per;
            }
        });
        match (selector.z_range(doc), selector.depth_from_vectors(doc)) {
            (Some((low, high)), Some(depth)) => {
                let range = if (high - low).abs() < 1e-9 {
                    shown_length(low, units)
                } else {
                    tr!(
                        "selector-z-range",
                        low = shown_length(low, units),
                        high = shown_length(high, units)
                    )
                };
                ui.label(tr!(
                    "selector-depth-gives",
                    depth = shown_length(depth, units),
                    z = range
                ));
            }
            _ => {
                ui.colored_label(ui.visuals().warn_fg_color, tr!("selector-no-z"));
            }
        }
    });
}

/// The line under a Vector Selector's tick: how many vectors pass it now, open and closed,
/// with Select them, or orange when none do. Whether Select them was pressed.
fn selector_count(
    ui: &mut egui::Ui,
    selector: &powerwhittle_core::selector::Selector,
    doc: &powerwhittle_core::document::Document,
) -> bool {
    let picked = selector.picked(doc);
    if picked.is_empty() {
        ui.colored_label(ui.visuals().warn_fg_color, tr!("selector-none"));
        return false;
    }
    let open = picked
        .iter()
        .filter(|id| doc.vectors.get(id).is_some_and(|p| !p.closed))
        .count();
    let closed = picked.len() - open;
    ui.horizontal_wrapped(|ui| {
        ui.strong(tr!("selector-count", count = picked.len()));
        ui.weak(tr!("selector-count-split", open = open, closed = closed));
        ui.button(tr!("selector-select"))
            .on_hover_hint(tr!("selector-select.tooltip"))
            .clicked()
    })
    .inner
}

/// `value` to three places at most, without trailing zeros.
pub(super) fn trimmed(value: f64) -> String {
    let text = format!("{value:.3}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// The Rest Machining section of a toolpath form: the tools that cut before this one
/// (picked from the database, each removable), and, once there are any, the minimum
/// detail and overlap. Kept as `rest` in the form's settings.
/// A toolpath form's Vector Selector: associated, the toolpath takes the vectors that pass
/// it (open, closed, on which layers) each time it is calculated, as templates need.
/// Its count of the vectors passing now and its Select them button come from `doc`; whether
/// Select them was pressed.
pub(super) fn selector_section(
    ui: &mut egui::Ui,
    params: &mut Value,
    doc: &powerwhittle_core::document::Document,
    units: Units,
) -> bool {
    use powerwhittle_core::selector::{ClosedKind, Layers, Selector};
    let layer_names: Vec<String> = doc.layers.iter().map(|l| l.name.clone()).collect();
    let before = Selector::of(params);
    let mut on = before.is_some();
    let mut selector = before.clone().unwrap_or_else(|| Selector {
        bit_diameter: params["tool"]["diameter"].as_f64(),
        ..Selector::default()
    });
    let mut select = false;
    ui.group(|ui| {
        ui.set_width(ui.available_width());
        ui.checkbox(&mut on, tr!("selector-associate"))
            .on_hover_hint(tr!("selector-associate.tooltip"));
        if !on {
            return;
        }
        select = selector_count(ui, &selector, doc);
        ui.checkbox(&mut selector.open_vectors, tr!("selector-open-vectors"));
        ui.checkbox(&mut selector.closed_vectors, tr!("selector-closed-vectors"));
        // which closed vectors: all, only circles, or only circles of a size
        ui.add_enabled_ui(selector.closed_vectors, |ui| {
            ui.indent("closed_kind", |ui| {
                ui.radio_value(
                    &mut selector.closed_kind,
                    ClosedKind::AllClosedVectors,
                    tr!("selector-all-closed"),
                );
                ui.radio_value(
                    &mut selector.closed_kind,
                    ClosedKind::OnlyCircles,
                    tr!("selector-only-circles"),
                )
                .on_hover_hint(tr!("selector-only-circles.tooltip"));
                if selector.closed_kind != ClosedKind::OnlyCircles {
                    return;
                }
                ui.indent("circles", |ui| circles_choice(ui, &mut selector, units));
            });
        });
        for (layers, label) in [
            (Layers::AllVisibleLayers, t!("All visible layers")),
            (Layers::CurrentLayerOnly, t!("Current layer only")),
            (Layers::SelectedLayers, t!("Selected layers")),
        ] {
            ui.radio_value(&mut selector.layers, layers, label);
        }
        if selector.layers == Layers::SelectedLayers {
            for name in &layer_names {
                let mut ticked = selector.layer_names.contains(name);
                if ui.checkbox(&mut ticked, name).changed() {
                    if ticked {
                        selector.layer_names.push(name.clone());
                    } else {
                        selector.layer_names.retain(|n| n != name);
                    }
                }
            }
        }
        z_filter(ui, &mut selector, units);
        depth_from_z(ui, &mut selector, doc, units);
    });
    let after = on.then_some(selector);
    if let Some(selector) = &after {
        // the depth field shows the depth the vectors' Z give, as it will be cut
        selector.set_depth(doc, params);
    }
    if after != before {
        match after {
            Some(selector) => {
                params["selector"] =
                    serde_json::to_value(&selector).expect("selector settings serialise");
            }
            None => {
                if let Some(map) = params.as_object_mut() {
                    map.remove("selector");
                }
            }
        }
    }
    select
}

/// A flat toolpath's Flat on a locked face, on a rotary job: wrapped round the part (off,
/// the usual) or cut flat with A locked, at the face the cut is drawn on or an angle typed.
pub(super) fn locked_face_section(ui: &mut egui::Ui, params: &mut Value) {
    use powerwhittle_core::locked_face::{KEY, LockedFace};
    let before = LockedFace::of(params);
    let mut on = before.is_some();
    let mut face = before.unwrap_or_default();
    ui.group(|ui| {
        ui.set_width(ui.available_width());
        ui.checkbox(&mut on, tr!("locked-face"))
            .on_hover_hint(tr!("locked-face.tooltip"));
        if !on {
            return;
        }
        ui.indent("locked_face", |ui| {
            let mut own = face.angle.is_some();
            ui.checkbox(&mut own, tr!("locked-face-own-angle"))
                .on_hover_hint(tr!("locked-face-own-angle.tooltip"));
            face.angle = own.then(|| face.angle.unwrap_or(0.0));
            if let Some(angle) = &mut face.angle {
                ui.horizontal(|ui| {
                    ui.label(tr!("locked-face-angle"));
                    ui.add(
                        powerwhittle_bug_report::number::Number::new(angle)
                            .name(tr!("locked-face-angle"))
                            .range(-360.0..=360.0)
                            .suffix("°"),
                    );
                });
            }
        });
    });
    let after = on.then_some(face);
    if after != before {
        match after {
            Some(face) => {
                params[KEY] = serde_json::to_value(face).expect("a locked face serialises");
            }
            None => {
                if let Some(map) = params.as_object_mut() {
                    map.remove(KEY);
                }
            }
        }
    }
}

pub(super) fn rest_section(
    ui: &mut egui::Ui,
    params: &mut Value,
    tools: &ToolDatabase,
    slots: &[Option<String>],
    units: powerwhittle_core::document::Units,
) -> Option<ListAsk> {
    use powerwhittle_core::rest::Rest;
    let mut rest: Rest = params
        .get("rest")
        .and_then(|r| serde_json::from_value(r.clone()).ok())
        .unwrap_or_default();
    let before = rest.clone();
    let mut ask = None;
    ui.group(|ui| {
        ui.set_width(ui.available_width());
        ui.strong(tr!("rest-title"))
            .on_hover_hint(tr!("rest-title.tooltip"));
        let mut after = serde_json::to_value(&rest.after).expect("tools serialize");
        let (changed, asked) = tool_list(
            ui,
            "rest_after",
            &mut after,
            tools,
            slots,
            &tr!("rest-off"),
            units,
        );
        ask = asked;
        if changed && let Ok(list) = serde_json::from_value(after) {
            rest.after = list;
        }
        if !rest.after.is_empty() {
            egui::Grid::new("rest_settings")
                .num_columns(2)
                .show(ui, |ui| {
                    ui.label(tr!("rest-minimum-detail"))
                        .on_hover_hint(tr!("rest-minimum-detail.tooltip"));
                    form::length_edit(
                        ui,
                        &tr!("rest-minimum-detail"),
                        &mut rest.minimum_detail,
                        units,
                        0.0,
                    );
                    ui.end_row();
                    ui.label(tr!("rest-overlap"))
                        .on_hover_hint(tr!("rest-overlap.tooltip"));
                    form::length_edit(ui, &tr!("rest-overlap"), &mut rest.overlap, units, 0.0);
                    ui.end_row();
                });
        }
    });
    if rest != before {
        params["rest"] = serde_json::to_value(&rest).expect("rest settings serialise");
    }
    ask
}

/// The `n`th category of a drop-down, filling its width, set apart as menus set theirs
/// ([`super::chrome::menu_group`]).
pub(super) fn bordered(ui: &mut egui::Ui, n: usize, add: impl FnOnce(&mut egui::Ui)) {
    super::chrome::menu_group(ui, n, add);
}
