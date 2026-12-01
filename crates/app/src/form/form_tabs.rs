//! A tool form split into tabs across its top, so its settings are a few short pages
//! instead of one long scroll: the same tabs, in the same order, on every form of a kind.
//! A toolpath's: Bit & Depth, its own, Where, Movement, Finishing, Defaults. A design
//! tool's: Shape, Size & Place, Options, Defaults.
//!
//! Each setting's tab comes from its block (`x-group`), its strip (`x-tab`), its key or its
//! kind, by one table per kind of form ([`tab_of`]); a toolpath setting the table does not
//! name goes on the toolpath's own tab. A tab with nothing on it is left out, and Defaults
//! is always last.
//!
//! A tab that would hold only one setting folds into a neighbour ([`FOLDS`]), keeping its
//! block's heading, so no tab is turned to for a single thing.

use super::{AFTER_TOOL, CUTTING_DEPTHS, Field, HoverHint, KNIFE, Value, WHICH_SIDE, egui, tr};

/// One of a tool form's tabs, in the order they stand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FormTab {
    /// The bit, the bits that clear before it, how deep and which side: what cuts, and
    /// how far.
    #[default]
    Cutting,
    /// The toolpath's own settings (Clear Pocket, Strategy, Fill…), named for the tool.
    Own,
    /// What is cut: the vector selector, rest machining, boundaries, locked faces, Project
    /// onto 3D Model.
    Where,
    /// How the bit gets there and moves: ramps, leads, order, start points, corners, cut
    /// direction, tabs, pecks.
    Movement,
    /// What is left for a last pass: allowances.
    Finishing,
    /// A design tool's: what it makes (its style, kind, text, pattern, counts).
    Shape,
    /// A design tool's: how big, and where (lengths, positions, spacing, turns).
    Place,
    /// A design tool's: what it does with what it made (layers, groups, combining, the
    /// switches).
    Options,
    /// The name, and the form's saved settings.
    Defaults,
}

/// Every toolpath tab, in the order they stand.
pub const ALL: [FormTab; 6] = [
    FormTab::Cutting,
    FormTab::Own,
    FormTab::Where,
    FormTab::Movement,
    FormTab::Finishing,
    FormTab::Defaults,
];

/// Every design tab, in the order they stand.
pub const DESIGN: [FormTab; 4] = [
    FormTab::Shape,
    FormTab::Place,
    FormTab::Options,
    FormTab::Defaults,
];

/// Which tabs a form has: a toolpath's (it picks a bit) or a design tool's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormKind {
    Toolpath,
    Design,
}

/// The forms that keep to one page with no saved settings: their settings stand beside a
/// preview of their own (Trace Bitmap's trace window), set up the job (which has its own
/// defaults) or place an imported model, or change something already made (a layer's, a component's properties).
const NOT_A_TOOL: [&str; 6] = [
    "trace_bitmap",
    "job_setup",
    "material_setup",
    "orientate_3d_model",
    "keep_out_zones",
    "notes",
];

/// The fewest settings a design tool's form splits into tabs at: fewer stand on one page.
const DESIGN_TABBED_AT: usize = 8;

/// Whether form `id` makes something, so has saved settings and a default: every tool's
/// but those of [`NOT_A_TOOL`] and the properties of something made.
pub fn has_defaults(id: &str, fields: &[Field]) -> bool {
    !fields.is_empty() && !NOT_A_TOOL.contains(&id) && !id.ends_with("_properties")
}

/// What kind of tabbed form `fields` (form `id`'s) make, if they are tabbed: a toolpath's,
/// or a design tool's with [`DESIGN_TABBED_AT`] settings or more.
pub fn kind(id: &str, fields: &[Field]) -> Option<FormKind> {
    if super::picks_bits(fields) {
        return Some(FormKind::Toolpath);
    }
    let settings = fields.iter().filter(|f| f.key != "name").count();
    (has_defaults(id, fields) && settings >= DESIGN_TABBED_AT).then_some(FormKind::Design)
}

/// The blocks of a design tool's that say what it makes.
const SHAPE_GROUPS: [&str; 4] = ["Pattern", "Sequence", "Include", "Ornament"];

/// The blocks of a design tool's that size it.
const PLACE_GROUPS: [&str; 2] = ["Depth", "3D carving"];

/// A design tool's settings for how big it is and where.
const PLACE_KEYS: [&str; 30] = [
    "x",
    "y",
    "position",
    "placing",
    "anchor",
    "datum",
    "around",
    "size",
    "height",
    "width",
    "length",
    "box_size",
    "margin",
    "offset",
    "spacing",
    "spacing_x",
    "spacing_y",
    "shift_x",
    "shift_y",
    "distance",
    "align",
    "alignment",
    "orientation",
    "rotation",
    "arc_rotation",
    "turn",
    "start",
    "end",
    "in_material",
    "fit_material",
];

/// A design tool's settings for what it does with what it made.
const OPTION_KEYS: [&str; 16] = [
    "combine",
    "group_copies",
    "group_vectors",
    "place_on_layer",
    "layer_name",
    "layers",
    "layer_names",
    "create_copies_on_new_layer",
    "remove_original_parts",
    "colour",
    "appearance",
    "visible",
    "bake",
    "boundary_layer",
    "filler_layer",
    "more_sheets",
];

/// The tab a design tool's setting stands on. Its name (a component's) is one of its
/// Options.
fn design_tab(f: &Field) -> FormTab {
    let key = f.key.as_str();
    if key == "name" {
        return FormTab::Options;
    }
    if let Some(group) = f.group.as_deref() {
        return if SHAPE_GROUPS.contains(&group) {
            FormTab::Shape
        } else if PLACE_GROUPS.contains(&group) {
            FormTab::Place
        } else {
            FormTab::Options
        };
    }
    let length =
        matches!(&f.kind, super::Kind::Number { unit, .. } if unit.as_deref() == Some("mm"));
    if OPTION_KEYS.contains(&key) {
        FormTab::Options
    } else if PLACE_KEYS.contains(&key) || length {
        FormTab::Place
    } else if matches!(f.kind, super::Kind::Bool | super::Kind::Padlock) {
        FormTab::Options
    } else {
        FormTab::Shape
    }
}

/// The tab setting `f` of form `fields` stands on, once a tab of one setting or block has
/// folded into its neighbour.
pub fn tab_of(fields: &[Field], f: &Field) -> FormTab {
    Folds::of(fields).of_tab(own_tab(fields, f))
}

/// The tab setting `f` of form `fields` belongs on, before any tab folds.
fn own_tab(fields: &[Field], f: &Field) -> FormTab {
    if super::picks_bits(fields) {
        toolpath_tab(f)
    } else {
        design_tab(f)
    }
}

/// Where a tab of one setting goes, tried in order, the first that holds anything taking
/// it: Where onto the toolpath's own tab, Finishing onto Movement, Movement onto the own
/// tab, the own tab onto Bit & Depth, and a Bit & Depth of the bit alone onto the own tab
/// (the bit still first on it); a design tool's Options onto Size & Place, and each of Shape
/// and Size & Place onto the other. Taken in this order, so a tab that took another's
/// setting has two, and stays.
pub const FOLDS: [(FormTab, &[FormTab]); 8] = [
    (FormTab::Where, &[FormTab::Own, FormTab::Cutting]),
    (
        FormTab::Finishing,
        &[FormTab::Movement, FormTab::Own, FormTab::Cutting],
    ),
    (FormTab::Movement, &[FormTab::Own, FormTab::Cutting]),
    (FormTab::Own, &[FormTab::Cutting]),
    (
        FormTab::Cutting,
        &[
            FormTab::Own,
            FormTab::Where,
            FormTab::Movement,
            FormTab::Finishing,
        ],
    ),
    (FormTab::Options, &[FormTab::Place, FormTab::Shape]),
    (FormTab::Place, &[FormTab::Shape, FormTab::Options]),
    (FormTab::Shape, &[FormTab::Place, FormTab::Options]),
];

/// Which tab each tab's settings stand on, once the tabs of one setting have folded
/// ([`FOLDS`]).
struct Folds([FormTab; TAB_COUNT]);

/// How many kinds of tab there are.
const TAB_COUNT: usize = FormTab::Defaults as usize + 1;

impl Folds {
    fn of(fields: &[Field]) -> Self {
        let mut onto = ORDER;
        let own: Vec<FormTab> = fields.iter().map(|f| own_tab(fields, f)).collect();
        // the settings on `tab`, as the tabs stand folded so far
        let settings = |onto: &[FormTab; TAB_COUNT], tab: FormTab| -> usize {
            own.iter().filter(|&&t| onto[t as usize] == tab).count()
        };
        for (from, to) in FOLDS {
            if settings(&onto, from) != 1 {
                continue;
            }
            if let Some(&to) = to.iter().find(|&&t| settings(&onto, t) > 0) {
                for tab in &mut onto {
                    if *tab == from {
                        *tab = to;
                    }
                }
            }
        }
        Self(onto)
    }

    fn of_tab(&self, tab: FormTab) -> FormTab {
        self.0[tab as usize]
    }
}

/// Every kind of tab, by its number.
const ORDER: [FormTab; TAB_COUNT] = [
    FormTab::Cutting,
    FormTab::Own,
    FormTab::Where,
    FormTab::Movement,
    FormTab::Finishing,
    FormTab::Shape,
    FormTab::Place,
    FormTab::Options,
    FormTab::Defaults,
];

/// The blocks whose settings say what cuts and how deep.
const CUTTING_GROUPS: [&str; 5] = [
    CUTTING_DEPTHS,
    WHICH_SIDE,
    KNIFE,
    "Carving bit",
    "Larger Area Clearance Bit",
];

/// The blocks that say what is cut, and what is left alone.
const WHERE_GROUPS: [&str; 5] = [
    "Machining Limit Boundary",
    "Boundary",
    "Rest Machining",
    "What the bits before left",
    "Along the part",
];

/// The blocks about how the bit moves.
const MOVEMENT_GROUPS: [&str; 6] = [
    "Ramp",
    "Ramp Plunge Moves",
    "Ordering",
    "Cut Direction",
    "Tabs",
    "Peck Drilling",
];

/// The blocks about what a last pass takes off.
const FINISHING_GROUPS: [&str; 2] = ["Machining Allowance", "Machine Vectors…"];

/// The tab a toolpath's setting stands on.
fn toolpath_tab(f: &Field) -> FormTab {
    let in_group = |groups: &[&str]| f.group.as_deref().is_some_and(|g| groups.contains(&g));
    match f.key.as_str() {
        "name" => return FormTab::Defaults,
        "tool" | "tools" | "clearance_tools" => return FormTab::Cutting,
        "bits_before" | "project_onto_model" => return FormTab::Where,
        // the order the vectors are cut in, and where each starts
        "use_vector_selection_order" | "use_selection_order" | "use_vector_start_points" => {
            return FormTab::Movement;
        }
        // a rotary toolpath's stock left on, outside any block
        "allowance" if f.group.is_none() => return FormTab::Finishing,
        key if key == AFTER_TOOL => return FormTab::Where,
        _ => {}
    }
    if f.group.as_deref() == Some(cmd_surfacing_toolpath::AREA_GROUP) || in_group(&CUTTING_GROUPS) {
        FormTab::Cutting
    } else if in_group(&WHERE_GROUPS) {
        FormTab::Where
    } else if f.tab.is_some() || in_group(&MOVEMENT_GROUPS) {
        // Profile's Leads, Order, Start At and Corners: blocks of their own on Movement
        FormTab::Movement
    } else if in_group(&FINISHING_GROUPS) {
        FormTab::Finishing
    } else {
        FormTab::Own
    }
}

/// Whether form `id` is split into tabs: a toolpath's, or a design tool's of two settings or
/// more.
pub fn tabbed(id: &str, fields: &[Field]) -> bool {
    kind(id, fields).is_some()
}

/// The tabs `fields` fill, in order, Defaults always last.
pub fn tabs_of(fields: &[Field]) -> Vec<FormTab> {
    tabs_with(fields, true)
}

/// [`tabs_of`], with Defaults left out when the form's saved settings are not `shown` and
/// nothing else stands on it (a drawing tool's, switched off in Advanced).
pub fn tabs_with(fields: &[Field], shown: bool) -> Vec<FormTab> {
    let mut tabs = all_tabs(fields);
    if !shown && on_tab(fields, FormTab::Defaults).is_empty() {
        tabs.retain(|&t| t != FormTab::Defaults);
    }
    tabs
}

/// Every tab `fields` fill, Defaults always last.
fn all_tabs(fields: &[Field]) -> Vec<FormTab> {
    let all: &[FormTab] = if super::picks_bits(fields) {
        &ALL
    } else {
        &DESIGN
    };
    let folds = Folds::of(fields);
    let filled: Vec<FormTab> = fields
        .iter()
        .map(|f| folds.of_tab(own_tab(fields, f)))
        .collect();
    all.iter()
        .copied()
        .filter(|&t| t == FormTab::Defaults || filled.contains(&t))
        .collect()
}

/// The fields on `tab`, in the form's order (a setting folded onto it stands where it would
/// on one page: the bit first, what is cut under the depths).
pub fn on_tab(fields: &[Field], tab: FormTab) -> Vec<&Field> {
    let folds = Folds::of(fields);
    fields
        .iter()
        .filter(|f| folds.of_tab(own_tab(fields, f)) == tab)
        .collect()
}

/// The tab a form's own extras stand on (Profile's Edit Tabs…, a pattern's preview): a
/// toolpath's own tab, or a design tool's first.
pub fn extras_tab(fields: &[Field]) -> FormTab {
    if super::picks_bits(fields) {
        Folds::of(fields).of_tab(FormTab::Own)
    } else {
        tabs_of(fields).first().copied().unwrap_or(FormTab::Shape)
    }
}

/// Whether a field's value is not the one a new form opens with. The bits are left out:
/// a form always has one picked, and it is not a setting of the form's own.
fn changed(f: &Field, params: &Value, defaults: &Value) -> bool {
    !super::drawn_by_tool(&f.key) && f.key != "name" && params.get(&f.key) != defaults.get(&f.key)
}

/// The tabs holding a setting changed from what a new form opens with (`defaults`): each
/// gets a blue dot.
pub fn changed_tabs(fields: &[Field], params: &Value, defaults: &Value) -> Vec<FormTab> {
    let mut tabs: Vec<FormTab> = fields
        .iter()
        .filter(|f| changed(f, params, defaults))
        .map(|f| tab_of(fields, f))
        .collect();
    tabs.sort();
    tabs.dedup();
    tabs
}

/// The keys of the settings changed from what a new form opens with: each gets a blue bar.
pub fn changed_keys(fields: &[Field], params: &Value, defaults: &Value) -> Vec<String> {
    fields
        .iter()
        .filter(|f| changed(f, params, defaults))
        .map(|f| f.key.clone())
        .collect()
}

/// The tabs a warning or error in `said` is about: those holding a setting, or a block,
/// it names, and the bit's when `about_bit` (a drill on a toolpath that cuts sideways, a
/// router bit on a laser's). Each gets a red dot.
pub fn warned_tabs(fields: &[Field], said: &[&str], about_bit: bool) -> Vec<FormTab> {
    let said: Vec<String> = said.iter().map(|s| s.to_lowercase()).collect();
    let names = |text: &str| -> bool {
        let text = text.trim().to_lowercase();
        // a word of two letters ("D") would be found everywhere
        text.chars().count() > 2 && said.iter().any(|s| names_whole(s, &text))
    };
    let mut tabs: Vec<FormTab> = fields
        .iter()
        .filter(|f| {
            names(&f.label)
                || f.group
                    .as_deref()
                    .is_some_and(|g| names(&super::setting_text(g)))
                || f.tab
                    .as_deref()
                    .is_some_and(|t| names(&super::setting_text(t)))
        })
        .map(|f| tab_of(fields, f))
        .collect();
    if about_bit {
        tabs.push(Folds::of(fields).of_tab(FormTab::Cutting));
    }
    tabs.sort();
    tabs.dedup();
    tabs
}

/// Whether `said` has `words` in it as whole words: "cut" is not in "cuts".
fn names_whole(said: &str, words: &str) -> bool {
    let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
    said.match_indices(words).any(|(at, _)| {
        edge(said[..at].chars().next_back()) && edge(said[at + words.len()..].chars().next())
    })
}

/// The tab holding the setting a help tour points at (`field:<key>`), for the form to turn
/// to it.
pub fn tab_of_mark(fields: &[Field], mark: &str) -> Option<FormTab> {
    let key = mark.strip_prefix("field:")?;
    fields
        .iter()
        .find(|f| f.key == key)
        .map(|f| tab_of(fields, f))
}

/// A tab's name: the toolpath's own tab is named for the tool (`own`).
pub fn name(tab: FormTab, own: &str) -> String {
    match tab {
        FormTab::Cutting => tr!("form-tab-cutting"),
        FormTab::Own => own.to_owned(),
        FormTab::Where => tr!("form-tab-where"),
        FormTab::Movement => tr!("form-tab-movement"),
        FormTab::Finishing => tr!("form-tab-finishing"),
        FormTab::Shape => tr!("form-tab-shape"),
        FormTab::Place => tr!("form-tab-place"),
        FormTab::Options => tr!("form-tab-options"),
        FormTab::Defaults => tr!("form-tab-defaults"),
    }
}

/// The name of toolpath `id`'s own tab, short (Pocket, Profile, V-Carve); `fallback`, the
/// form's name, for a tool with none (an add-on's).
pub fn own_name(id: &str, fallback: &str) -> String {
    powerwhittle_i18n::tr_or(&own_key(id), fallback)
}

/// The key of toolpath `id`'s own tab name: `form-tab-own-` and its id, hyphenated.
pub fn own_key(id: &str) -> String {
    powerwhittle_i18n::key_of("form-tab-own", id)
}

/// What a tab holds, on hover.
pub fn hint(tab: FormTab) -> String {
    match tab {
        FormTab::Cutting => tr!("form-tab-cutting.tooltip"),
        FormTab::Own => tr!("form-tab-own-hint"),
        FormTab::Where => tr!("form-tab-where.tooltip"),
        FormTab::Movement => tr!("form-tab-movement.tooltip"),
        FormTab::Finishing => tr!("form-tab-finishing.tooltip"),
        FormTab::Shape => tr!("form-tab-shape.tooltip"),
        FormTab::Place => tr!("form-tab-place.tooltip"),
        FormTab::Options => tr!("form-tab-options.tooltip"),
        FormTab::Defaults => tr!("form-tab-defaults.tooltip"),
    }
}

/// How a tab is marked: a red dot for a warning on it, else a blue one for a changed
/// setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dot {
    Warned,
    Changed,
}

/// The strip of tabs across a form's top, `picked` the one shown; a dot on each tab
/// `dots` names. Whether another tab was picked.
pub fn strip(
    ui: &mut egui::Ui,
    tabs: &[FormTab],
    picked: &mut FormTab,
    own: &str,
    dots: &dyn Fn(FormTab) -> Option<Dot>,
) -> bool {
    let before = *picked;
    ui.horizontal_wrapped(|ui| {
        for &tab in tabs {
            let response = ui
                .selectable_label(*picked == tab, name(tab, own))
                .on_hover_hint(hint(tab));
            crate::marks::note(ui, &format!("form-tab:{tab:?}"), response.rect);
            if let Some(dot) = dots(tab) {
                let colour = match dot {
                    Dot::Warned => ui.visuals().error_fg_color,
                    Dot::Changed => changed_colour(ui.visuals().dark_mode),
                };
                let r = ui.spacing().interact_size.y * 0.12;
                let at = response.rect.right_top() + egui::vec2(-r, r);
                ui.painter().circle_filled(at, r, colour);
            }
            if response.clicked() {
                *picked = tab;
            }
        }
    });
    *picked != before
}

/// The blue of a changed setting's bar and its tab's dot: the selection blue, which reads
/// on both themes.
pub fn changed_colour(dark: bool) -> egui::Color32 {
    if dark {
        egui::Color32::from_rgb(0x5a, 0x9c, 0xf0)
    } else {
        egui::Color32::from_rgb(0x2a, 0x7b, 0xe4)
    }
}

/// The keys of the settings changed from a new form's, as [`set_changed`] last kept them:
/// the grid draws a blue bar beside each.
pub(super) fn changed_now(ctx: &egui::Context) -> Vec<String> {
    ctx.data(|d| d.get_temp::<Vec<String>>(changed_id()))
        .unwrap_or_default()
}

/// Keeps which settings are changed from a new form's, for this frame's grid
/// ([`changed_now`]); empty for a form that marks none.
pub fn set_changed(ctx: &egui::Context, keys: Vec<String>) {
    ctx.data_mut(|d| d.insert_temp(changed_id(), keys));
}

fn changed_id() -> egui::Id {
    egui::Id::unique("form_changed_settings")
}

#[cfg(test)]
mod tests;
