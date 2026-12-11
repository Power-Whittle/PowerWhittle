//! Laying a form out: its tabs, plain rows, grids, diagram and hover help.

use super::{
    BESIDE_ROWS, BESIDE_SHARE, DIAGRAM_ASPECT, DIAGRAM_ROWS, FIELD_PICTURE_ROWS, FIELDS_LEAST_ROWS,
    Field, HoverHint, Kind, Look, Number, Units, Value, Widget, edit, egui, round, tr,
};

/// [`show`] for `params` somewhere inside the form, whose top-level parameters are `top`.
pub(super) fn show_within(
    ui: &mut egui::Ui,
    fields: &[&Field],
    params: &mut Value,
    look: &Look,
    top: &Value,
) -> bool {
    let shown: Vec<&Field> = fields
        .iter()
        .copied()
        // a section's own settings decide first, as for greying ([`super::When::judged`]):
        // a setting shown while its neighbour is ticked follows that neighbour
        .filter(|f| f.when.as_ref().is_none_or(|w| w.judged(params, top)))
        // a padlock is drawn in its section's title
        .filter(|f| !super::columns::is_padlock(f))
        .collect();
    let mut changed = false;
    // neighbours in one tab strip, or one group, make a block; the rest stand as they are
    let mut rest = shown.as_slice();
    while let Some(first) = rest.first() {
        let together = |f: &&&Field| match (&first.tab, &f.tab) {
            (Some(_), Some(_)) => true,
            (None, None) => first.group.is_some() && f.group == first.group,
            _ => false,
        };
        let n = rest.iter().take_while(together).count().max(1);
        let (block, after) = rest.split_at(n);
        changed |= if first.tab.is_some() {
            tabs(ui, block, params, look, top)
        } else if let Some(group) = &first.group {
            ui.group(|ui| {
                ui.set_width(ui.available_width());
                ui.strong(super::setting_text(group));
                let mut changed = with_diagram(ui, block, params, look, top);
                if let Some(end) = look.group_end {
                    changed |= end(ui, group, params);
                }
                changed
            })
            .inner
        } else {
            // settings in no group keep a block each, sized to itself, set apart from the
            // next as a grid's settings are ([`grid`])
            let loose = rest
                .iter()
                .take_while(|f| f.tab.is_none() && f.group.is_none())
                .count();
            let (block, after) = rest.split_at(loose);
            rest = after;
            let mut split = super::row_split::Split::begin(ui, loose);
            let drawn = ui.vertical(|ui| {
                let mut changed = false;
                for f in block {
                    split.setting(ui);
                    changed |= with_diagram(ui, std::slice::from_ref(f), params, look, top);
                }
                changed
            });
            split.end(ui, drawn.response.rect);
            changed |= drawn.inner;
            continue;
        };
        rest = after;
    }
    changed
}

/// The least share of its width a picture beside its settings may be squeezed to before it
/// goes above them instead.
const CROWDED_SHARE: f32 = 0.7;

/// `fields` ([`plain`]) with their picture ([`diagram`]): beside them, small, or across the
/// form above them, as Options ▸ Appearance ▸ Form pictures says ([`super::set_pictures`]).
/// Either way its letters are the form's text size ([`crate::lettered`]).
fn with_diagram(
    ui: &mut egui::Ui,
    fields: &[&Field],
    params: &mut Value,
    look: &Look,
    top: &Value,
) -> bool {
    use crate::lettered::{Fit, aspect, show};
    let Some(picture) = diagram(fields, params, look) else {
        return plain(ui, fields, params, look, top);
    };
    let row = ui.spacing().interact_size.y;
    let room = ui.available_width();
    if super::pictures(ui.ctx()) == crate::options::FormPictures::FullWidth {
        let width = room.min(row * DIAGRAM_ROWS * DIAGRAM_ASPECT);
        show(
            ui,
            &picture,
            egui::vec2(width, width / DIAGRAM_ASPECT),
            Fit::Whole,
        );
        return plain(ui, fields, params, look, top);
    }
    let ratio = aspect(ui.ctx(), &picture, Fit::Cut).unwrap_or(DIAGRAM_ASPECT);
    let width = (row * BESIDE_ROWS * ratio).min(room * BESIDE_SHARE);
    let gap = ui.spacing().item_spacing.x;
    let fields_width = room - width - gap;
    // the room at which the settings came out too wide for the picture beside them, last time
    let crowded_id = ui.scope_id().with(("crowded", &fields[0].key));
    let crowded = ui
        .data(|d| d.get_temp::<f32>(crowded_id))
        .is_some_and(|at| room <= at + 1.0);
    if crowded || fields_width < row * FIELDS_LEAST_ROWS {
        // too narrow to stand side by side: small, above them
        let width = (row * BESIDE_ROWS * ratio).min(room);
        show(ui, &picture, egui::vec2(width, width / ratio), Fit::Cut);
        return plain(ui, fields, params, look, top);
    }
    // the settings the picture marks stand beside it, those after the last one under both;
    // a picture of what a choice picks stands beside that choice
    let marked = fields
        .iter()
        .rposition(|f| f.dim.is_some())
        .map_or(1, |last| last + 1);
    let (beside, under) = fields.split_at(marked.min(fields.len()));
    let start = ui.cursor().min;
    let mut changed = false;
    let used = ui
        .scope(|ui| {
            ui.set_max_width(fields_width);
            changed = plain(ui, beside, params, look, top);
        })
        .response
        .rect;
    // a field wider than its share pushes the picture right, smaller, never over it
    let right = start.x + room;
    let left = (used.right() + gap).max(right - width);
    let wanted = width;
    let width = (right - left).clamp(0.0, width);
    if width < wanted * CROWDED_SHARE {
        // squeezed: from the next frame, above them, until the form is given more room
        ui.data_mut(|d| d.insert_temp(crowded_id, room));
        ui.ctx().request_repaint();
    }
    let place =
        egui::Rect::from_min_size(egui::pos2(left, start.y), egui::vec2(width, width / ratio));
    crate::lettered::paint(ui, &picture, place, Fit::Cut);
    let short = place.bottom() - ui.cursor().min.y;
    if short > 0.0 {
        ui.add_space(short);
    }
    ui.expand_to_include_rect(place);
    if !under.is_empty() {
        changed |= plain(ui, under, params, look, top);
    }
    changed
}

/// The picture of `fields` (`x-diagram`): the last one's that has one, so a choice shown
/// only for another choice draws the two together; `{}` in it stands for the field's value
/// in `params` (a picture of what is picked).
fn diagram(fields: &[&Field], params: &Value, look: &Look) -> Option<egui::Image<'static>> {
    fields
        .iter()
        .rev()
        .filter_map(|f| {
            let template = f.diagram.as_deref()?;
            Some(icon_path(
                template,
                params.get(&f.key).unwrap_or(&Value::Null),
            ))
        })
        .find_map(|path| (look.picture)(&path))
}

/// A measurement's callout letter, as the picture above it marks it, in `colour` (red on a
/// depth past the material).
fn dim_letter(ui: &mut egui::Ui, dim: &str, colour: egui::Color32) {
    ui.label(egui::RichText::new(dim).strong().color(colour))
        .on_hover_hint(tr!("form-marked-on-picture", dim = dim));
}

/// A strip of tabs over `fields`, the picked tab's fields under it; the pick is kept with
/// the form's other state in egui's memory.
pub(super) fn tabs(
    ui: &mut egui::Ui,
    fields: &[&Field],
    params: &mut Value,
    look: &Look,
    top: &Value,
) -> bool {
    let mut names: Vec<&str> = vec![];
    for f in fields {
        let name = f.tab.as_deref().unwrap_or_default();
        if !names.contains(&name) {
            names.push(name);
        }
    }
    let id = ui.scope_id().with(("form_tabs", &fields[0].key));
    let mut picked: usize = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    ui.horizontal_wrapped(|ui| {
        for (i, name) in names.iter().enumerate() {
            ui.selectable_value(&mut picked, i, super::setting_text(name));
        }
    });
    ui.data_mut(|d| d.insert_temp(id, picked));
    let name = names.get(picked).copied().unwrap_or_default();
    let shown: Vec<&Field> = fields
        .iter()
        .copied()
        .filter(|f| f.tab.as_deref() == Some(name))
        .collect();
    // a tab that is one section is framed by it already: no frame inside a frame
    if let [only] = shown[..]
        && only.section
    {
        return plain(ui, &shown, params, look, top);
    }
    ui.group(|ui| {
        ui.set_width(ui.available_width());
        plain(ui, &shown, params, look, top)
    })
    .inner
}

/// Fields as they stand: runs of ordinary fields share a grid; each section is a framed
/// block of its own, and the tool draws itself.
pub(super) fn plain(
    ui: &mut egui::Ui,
    fields: &[&Field],
    params: &mut Value,
    look: &Look,
    top: &Value,
) -> bool {
    let mut changed = false;
    let own_block = |f: &&Field| f.section || super::drawn_by_tool(&f.key);
    let mut rest = fields;
    while !rest.is_empty() {
        let run = rest.iter().position(own_block).unwrap_or(rest.len());
        let (plain, after) = rest.split_at(run);
        if !plain.is_empty() {
            changed |= grid(ui, plain, params, look, top);
        }
        let Some((section, after)) = after.split_first() else {
            break;
        };
        rest = after;
        if super::drawn_by_tool(&section.key) && !section.section {
            if let Some(tool) = look.tool {
                let place = ui.scope(|ui| tool(ui, &section.key, params)).response.rect;
                crate::marks::note(ui, &format!("field:{}", section.key), place);
            }
            continue;
        }
        let enabled = section.enabled.as_ref().is_none_or(|w| w.shown(top));
        let shown = ui.add_enabled_ui(enabled, |ui| {
            ui.group(|ui| {
                ui.set_width(ui.available_width());
                // a padlock in the title line, after its name (Model Size's size lock); not
                // pushed to the right edge, which can lie past what the panel shows
                let locked = ui
                    .horizontal(|ui| {
                        hover(
                            ui.strong(super::setting_text(&section.label)),
                            section.help.as_ref(),
                        );
                        let Kind::Group(inner) = &section.kind else {
                            return false;
                        };
                        super::columns::padlock(ui, inner, &mut params[&section.key])
                    })
                    .inner;
                let (edited, spare) =
                    section_body(ui, section, &mut params[&section.key], look, top);
                // more under the section's settings (Model Position in Material's
                // picture), given the settings holding the section
                let ended = look.group_end.is_some_and(|end| match spare {
                    Some(room) => {
                        let mut beside = ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(room)
                                .layout(egui::Layout::left_to_right(egui::Align::Center)),
                        );
                        end(&mut beside, &section.label, params)
                    }
                    None => end(ui, &section.label, params),
                });
                edited | ended | locked
            })
            .inner
        });
        crate::marks::note(ui, &format!("field:{}", section.key), shown.response.rect);
        changed |= shown.inner;
    }
    changed
}

/// The most of a grid's width its names take; a longer name wraps onto more lines.
const NAMES_SHARE: f32 = 0.6;

/// The text style settings (bold, italic, alignment, line spacing) shown as one row of
/// word processor buttons, where the first of them is; none when line spacing is alone
/// (a laser picture's line spacing is not text styling).
fn style_fields<'a>(fields: &[&'a Field]) -> Vec<&'a Field> {
    let style: Vec<&'a Field> = fields
        .iter()
        .copied()
        .filter(|f| super::format_bar::is_format(f))
        .collect();
    if style.iter().any(|f| f.key != "line_spacing") {
        style
    } else {
        vec![]
    }
}

/// What field `f`'s picture or widget reads besides its own value: a picture named by the
/// fields beside it reads them as they were this frame.
fn around(f: &Field, params: &Value, top: &Value) -> Value {
    match &f.kind {
        Kind::Choice(
            _,
            Widget::Icons {
                picture: Some(t), ..
            },
        ) if t.replace("{}", "").contains('{') => params.clone(),
        // the pattern maker draws its samples with the form's settings
        Kind::Sequence => params.clone(),
        // a length that turns into a percentage reads the tick beside it
        Kind::Number {
            percent_when: Some(w),
            ..
        } => serde_json::json!({ &w.key: params[&w.key] }),
        // a choice offered only while another says so reads the form's settings,
        // its own section's first
        Kind::Choice(options, _) if options.iter().any(|o| o.when.is_some()) => within(params, top),
        _ => Value::Null,
    }
}

/// A thin blue bar left of `label_rect` when setting `key` is changed from what a new form
/// opens with.
fn changed_bar(ui: &egui::Ui, key: &str, label_rect: egui::Rect) {
    if super::form_tabs::changed_now(ui.ctx())
        .iter()
        .any(|k| k == key)
    {
        let x = label_rect.left() - ui.spacing().item_spacing.x * 0.5;
        let bar = egui::Rect::from_x_y_ranges(x - 1.5..=x + 1.5, label_rect.y_range());
        let colour = super::form_tabs::changed_colour(ui.visuals().dark_mode);
        ui.painter().rect_filled(bar, 1.0, colour);
    }
}

/// The picture beside field `f`'s name, if it has one: the faces and icons widgets draw
/// their pictures themselves.
fn field_picture(f: &Field, params: &Value, look: &Look<'_>) -> Option<egui::Image<'static>> {
    let own = !matches!(
        f.kind,
        Kind::Choice(_, Widget::Faces { .. } | Widget::Icons { .. })
    );
    f.icon
        .as_ref()
        .filter(|_| own)
        .and_then(|template| (look.picture)(&icon_path(template, &params[&f.key])))
}

pub(super) fn grid(
    ui: &mut egui::Ui,
    fields: &[&Field],
    params: &mut Value,
    look: &Look,
    top: &Value,
) -> bool {
    let mut changed = false;
    // a long name wraps rather than pushing the settings beside it past the form's edge
    let names_width = ui.available_width() * NAMES_SHARE;
    // each setting set apart from the next (Options ▸ Appearance ▸ Setting rows)
    let grid = egui::Grid::new(ui.next_auto_id()).num_columns(2);
    super::row_split::grid(ui, grid, fields.len(), |ui, split| {
        let style = style_fields(fields);
        let styled = |f: &Field| style.iter().any(|s| s.key == f.key);
        // a rich text box has these buttons over it instead
        let rich = fields
            .iter()
            .any(|f| super::rich_text::is_rich(&f.key, params));
        for f in fields {
            if styled(f) && rich {
                continue;
            }
            if styled(f) {
                if style.first().is_some_and(|first| first.key == f.key) {
                    split.setting(ui);
                    ui.label(tr!("form-style"));
                    changed |= super::format_bar::row(ui, &style, params);
                    ui.end_row();
                }
                continue;
            }
            split.setting(ui);
            let picture = field_picture(f, params, look);
            let enabled = f.enabled.as_ref().is_none_or(|w| w.judged(params, top));
            // a cut depth reaching the material's bottom, or going past it
            let said = super::past_material::judged(&f.key, params, look);
            let red = said.as_ref().is_some_and(|(_, past)| *past);
            let label_rect = ui
                .add_enabled_ui(enabled, |ui| {
                    // in Options, New after the name and what it does under it
                    let help = f.help.as_deref();
                    super::explain::name_column(ui, &f.key, help, names_width, |ui| {
                        if let Some(picture) = picture {
                            let edge = ui.spacing().interact_size.y * FIELD_PICTURE_ROWS;
                            ui.add(picture.fit_to_exact_size(egui::vec2(edge, edge)));
                        }
                        if let Some(dim) = &f.dim {
                            let dark = ui.visuals().dark_mode;
                            let colour = if red {
                                ui.visuals().error_fg_color
                            } else {
                                super::dim_colour(dark)
                            };
                            dim_letter(ui, dim, colour);
                        }
                        let name = f.label_for(params, top);
                        let text: egui::WidgetText = match f.axis {
                            Some(axis) => crate::axes::label(name, axis).into(),
                            None => name.into(),
                        };
                        // what is left of the names' share after the picture and letter
                        let used = ui.cursor().min.x - ui.max_rect().min.x;
                        let wrap = (names_width - used).max(ui.spacing().interact_size.x);
                        let text = text.into_galley(
                            ui,
                            Some(egui::TextWrapMode::Wrap),
                            wrap,
                            egui::TextStyle::Body,
                        );
                        hover(ui.label(text), f.help.as_ref());
                    });
                })
                .response
                .rect;
            changed_bar(ui, &f.key, label_rect);
            let around = around(f, params, top);
            let edited = ui.add_enabled_ui(enabled, |ui| match &f.kind {
                // each font's name in that font, in a box that keeps its width
                Kind::Choice(options, _) if super::is_font(f) => {
                    let current = params[&f.key].as_str().unwrap_or_default().to_owned();
                    let picked = super::font_picker::pick(ui, options, &current);
                    if let Some(font) = &picked {
                        params[&f.key] = Value::String(font.clone());
                    }
                    picked.is_some_and(|font| font != current)
                }
                // Draw Text's words: a small word processor, which styles the text beside them
                Kind::Text { .. } if super::rich_text::is_rich(&f.key, params) => {
                    super::rich_text::edit(ui, params, look.units)
                }
                kind @ Kind::Number { .. } => {
                    super::inputs::remembering(ui, &f.label, kind, params, &f.key, &around, look)
                }
                kind => edit(ui, &f.label, kind, &mut params[&f.key], &around, look),
            });
            if let Some(help) = &f.help
                && edited.response.contains_pointer()
            {
                note_help(ui.ctx(), help);
            }
            changed |= edited.inner;
            let place = label_rect.union(edited.response.rect);
            crate::marks::note(ui, &format!("field:{}", f.key), place);
            if red {
                super::past_material::mark(ui, edited.response.rect);
            }
            ui.end_row();
            if let Some((words, past)) = said {
                super::past_material::say(ui, &words, past);
            }
        }
    });
    changed
}

/// A framed section's settings `value` under its title, with its picture: beside them, or
/// big with settings under it ([`super::columns::picture_box`]); numbers under a row of
/// pictures ([`super::columns::show`]) leave room under the first pictures, given back for
/// the section's own buttons (Reset rotation). Whether anything changed, and that room.
fn section_body(
    ui: &mut egui::Ui,
    section: &Field,
    value: &mut Value,
    look: &Look,
    top: &Value,
) -> (bool, Option<egui::Rect>) {
    let picture = section
        .icon
        .as_ref()
        .and_then(|template| (look.picture)(&icon_path(template, value)));
    let mut spare = None;
    let edited = ui
        .horizontal(|ui| {
            if let Kind::Group(inner) = &section.kind
                && super::columns::under_picture(inner)
            {
                return ui
                    .vertical(|ui| {
                        super::columns::picture_box(ui, picture.as_ref(), inner, value, look, top)
                    })
                    .inner;
            }
            if let Some(picture) = picture {
                ui.add(picture);
            }
            ui.vertical(|ui| match &section.kind {
                Kind::Group(inner) => {
                    let columns = super::columns::wanted(inner)
                        .then(|| super::columns::show(ui, inner, value, look))
                        .flatten();
                    if let Some((changed, super::columns::Spare(left))) = columns {
                        spare = left;
                        changed
                    } else {
                        let inner: Vec<&Field> = inner.iter().collect();
                        show_within(ui, &inner, value, look, top)
                    }
                }
                kind => edit(
                    ui,
                    &super::setting_text(&section.label),
                    kind,
                    value,
                    &Value::Null,
                    look,
                ),
            })
            .inner
        })
        .inner;
    (edited, spare)
}

/// The form's top-level settings `top` with those of the section being drawn (`local`) laid
/// over them, so a rule reads a setting as [`When::judged`] does.
pub(super) fn within(local: &Value, top: &Value) -> Value {
    let mut all = top.clone();
    if let (Some(all), Some(local)) = (all.as_object_mut(), local.as_object()) {
        all.extend(local.iter().map(|(k, v)| (k.clone(), v.clone())));
    }
    all
}

/// A section's settings without its frame or title: for a page that is the section, its name
/// already shown beside it (an Options page, named in the list on its left); true when
/// anything changed.
pub fn section_contents(
    ui: &mut egui::Ui,
    section: &Field,
    params: &mut Value,
    look: &Look,
) -> bool {
    let top = params.clone();
    let shown = ui.scope(|ui| section_body(ui, section, &mut params[&section.key], look, &top).0);
    crate::marks::note(ui, &format!("field:{}", section.key), shown.response.rect);
    shown.inner
}

/// `label`'s help, shown while the pointer is on it.
pub fn hover(label: egui::Response, help: Option<&String>) {
    if let Some(help) = help {
        if label.contains_pointer() {
            note_help(&label.ctx, help);
        }
        label.on_hover_hint(help);
    }
}

pub(super) fn help_id() -> egui::Id {
    egui::Id::unique("form_pointed_at_help")
}

/// Keeps what the setting under the pointer does, for a form that shows it in a box of its
/// own ([`pointed_at_help`]).
pub fn note_help(ctx: &egui::Context, help: &str) {
    ctx.data_mut(|d| d.insert_temp(help_id(), help.to_owned()));
}

/// Forgets the setting last pointed at: a form calls it before drawing its settings, so the
/// box shows nothing once the pointer is off them.
pub fn forget_help(ctx: &egui::Context) {
    ctx.data_mut(|d| d.remove::<String>(help_id()));
}

/// What the setting under the pointer does, as the form last drew it.
pub fn pointed_at_help(ctx: &egui::Context) -> Option<String> {
    ctx.data(|d| d.get_temp::<String>(help_id()))
}

/// A number box for a length kept in millimetres, shown and typed in `units` (`15 mm` reads
/// `0.5906 in` in an inch job, never `15 in`), at least `min`. Written back only when typed or
/// dragged, so switching units and back never changes it. `name` is what a screen reader
/// calls it: its label's words.
pub fn length_edit(
    ui: &mut egui::Ui,
    name: &str,
    mm: &mut f64,
    units: Units,
    min: f64,
) -> egui::Response {
    let per = units.per();
    let mut shown = *mm / per;
    let response = ui.add(
        Number::new(&mut shown)
            .range(min / per..=f64::INFINITY)
            .speed(0.1 / per)
            .suffix(format!(" {}", units.suffix()))
            .name(name),
    );
    if response.changed() {
        *mm = shown * per;
    }
    response
}

/// How a stored unit shows in `units`: the factor to divide by and the unit to show.
pub fn shown_in(unit: &str, units: Units) -> Option<(f64, &'static str)> {
    match (unit, units) {
        ("mm", Units::Inch) => Some((25.4, "in")),
        ("mm/min", Units::Inch) => Some((25.4, "in/min")),
        ("µm", Units::Inch) => Some((25_400.0, "in")),
        _ => None,
    }
}

/// One arrow click's step and how much a one-point drag changes a number shown in `unit`
/// (`integer`: a whole number), kept to `range`: the unit's own step, but small enough that a
/// short range (a few micrometres shown in inches) takes several clicks, and a drag a tenth of
/// a step a point (a whole number at least one), so an inch job never moves inches for a nudge of the mouse.
pub(super) fn feel(
    unit: Option<&str>,
    integer: bool,
    range: std::ops::RangeInclusive<f64>,
) -> (f64, f64) {
    let mut step = powerwhittle_bug_report::number::step_for(unit.unwrap_or_default(), integer);
    let span = range.end() - range.start();
    if !integer && span.is_finite() && span > 0.0 && step > span / 5.0 {
        step = 10f64.powf((span / 5.0).log10().floor());
    }
    // whole numbers drag at least one a point
    let speed = if integer {
        (step / 10.0).max(1.0)
    } else {
        step / 10.0
    };
    (step, speed)
}

/// The decimal places `step` needs.
pub(super) fn decimals(step: f64) -> usize {
    let places = (-step.log10()).ceil().max(0.0);
    // at most 15 places: a whole number of them
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "0..=15"
    )]
    let places = places.min(15.0) as usize;
    places
}

/// A section's picture for its value: `{}` stands for the value, `{name}` for its field `name`.
pub fn icon_path(template: &str, value: &Value) -> String {
    named(
        &template.replace("{}", value.as_str().unwrap_or_default()),
        value,
    )
}

/// `template` with each `{name}` the text of `fields`' field `name` (a choice's picture that
/// follows another choice: Profile's cut direction drawn for the side it machines).
pub(super) fn named(template: &str, fields: &Value) -> String {
    let mut path = template.to_owned();
    if let Some(fields) = fields.as_object() {
        for (name, v) in fields {
            if let Some(v) = v.as_str() {
                path = path.replace(&format!("{{{name}}}"), v);
            }
        }
    }
    path
}

/// The units a form itself sets: Job Setup's, beside its sizes. A tool picked on a toolpath
/// form carries its own units too (a metric bit in an inch job), but they are the bit's, never
/// the form's: the form stays in the job's units.
pub fn units_chosen(params: &Value) -> Option<Units> {
    [&params["units"], &params["size"]["units"]]
        .into_iter()
        .find_map(|u| serde_json::from_value(u.clone()).ok())
}

/// Writes `n` into `value` when it `changed`, rounded for a whole number; whether it changed.
pub(super) fn store(changed: bool, value: &mut Value, n: f64, integer: bool) -> bool {
    if changed {
        *value = if integer {
            Value::from(round(n))
        } else {
            Value::from(n)
        };
    }
    changed
}
