//! A row of named pictures with numbers standing under them (`x-under`): Interactive
//! Rotation's X, Y and Z degrees each under its own axis button, so the two take two rows
//! where a stack took four.

use super::{Field, HoverHint, Kind, Look, Value, Widget, edit, egui, inputs::NAMED_ICON_ROWS};

/// What [`show`] left over: the room under the options with no number of their own (the
/// first columns), for the section's own buttons (Reset rotation).
pub struct Spare(pub Option<egui::Rect>);

/// Whether `fields` has numbers to stand under a choice's pictures.
pub fn wanted(fields: &[Field]) -> bool {
    fields.iter().any(|f| f.under.is_some())
}

/// The choice's pictures, then its numbers in one row, each under the option of its own name;
/// `None` when the form is too narrow to keep the columns (then they stand stacked as ever).
/// Whether anything changed, and the room left free under the first columns.
pub fn show(
    ui: &mut egui::Ui,
    fields: &[Field],
    params: &mut Value,
    look: &Look,
) -> Option<(bool, Spare)> {
    let choice = fields.iter().find(|f| {
        matches!(&f.kind, Kind::Choice(_, Widget::Icons { named: true, .. }))
            && fields.iter().any(|n| n.under.as_deref() == Some(&f.key))
    })?;
    let Kind::Choice(options, _) = &choice.kind else {
        return None;
    };
    let edge = ui.spacing().interact_size.y * NAMED_ICON_ROWS;
    let column = edge + ui.spacing().button_padding.x * 2.0;
    let gap = ui.spacing().item_spacing.x;
    #[expect(clippy::cast_precision_loss, reason = "a handful of options")]
    let needed = options.len() as f32 * (column + gap);
    let room = ui
        .available_width()
        .min(ui.clip_rect().max.x - ui.cursor().min.x);
    if room < needed {
        return None;
    }
    let mut changed = false;
    // the choice's name over its pictures, as a row of them has no room for it beside
    ui.label(&choice.label);
    let left = ui.cursor().min.x;
    for f in fields.iter().filter(|f| f.under.is_none()) {
        changed |= edit(
            ui,
            &f.label,
            &f.kind,
            &mut params[&f.key],
            &Value::Null,
            look,
        );
    }
    let row = ui.spacing().interact_size.y;
    let (line, _) = ui.allocate_exact_size(egui::vec2(needed, row), egui::Sense::hover());
    let mut spare: Option<egui::Rect> = None;
    let mut numbered = false;
    for (i, option) in options.iter().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "a handful of options")]
        let x = left + i as f32 * (column + gap);
        let place = egui::Rect::from_min_size(egui::pos2(x, line.top()), egui::vec2(column, row));
        let number = fields
            .iter()
            .find(|f| f.under.as_deref() == Some(&choice.key) && f.key == option.value);
        let Some(number) = number else {
            // the columns before the first number are left for the section's own buttons
            if !numbered {
                spare = Some(spare.map_or(place, |s| s.union(place)));
            }
            continue;
        };
        numbered = true;
        let mut inside = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(place)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        let edited = edit(
            &mut inside,
            &number.label,
            &number.kind,
            &mut params[&number.key],
            &Value::Null,
            look,
        );
        changed |= edited;
        crate::marks::note(&inside, &format!("field:{}", number.key), inside.min_rect());
    }
    Some((changed, Spare(spare)))
}

/// The `x-under` of a field standing in one row under its section's picture (Model Size's X
/// and Y, under the arrows the picture draws for them).
pub const UNDER_PICTURE: &str = "picture";

/// How many rows tall a section's picture is when settings stand under it: big enough to read
/// the axis letters on it.
pub const PICTURE_BOX_ROWS: f32 = 5.0;

/// Whether `fields` has settings to stand under the section's picture.
pub fn under_picture(fields: &[Field]) -> bool {
    fields
        .iter()
        .any(|f| f.under.as_deref() == Some(UNDER_PICTURE))
}

/// A section with its picture big on the left, its other settings beside it centered on the
/// picture's height (Model Size's Z level with the model's middle), and the settings marked
/// [`UNDER_PICTURE`] in one row under it (X and Y, under their arrows). Whether anything
/// changed.
pub fn picture_box(
    ui: &mut egui::Ui,
    picture: Option<&egui::Image<'static>>,
    fields: &[Field],
    params: &mut Value,
    look: &Look,
    top: &Value,
) -> bool {
    let row = ui.spacing().interact_size.y;
    let edge = row * PICTURE_BOX_ROWS;
    let mut changed = false;
    let beside: Vec<&Field> = fields
        .iter()
        .filter(|f| f.under.as_deref() != Some(UNDER_PICTURE) && !is_padlock(f))
        .collect();
    ui.horizontal(|ui| {
        if let Some(picture) = picture {
            let ratio = crate::lettered::aspect(ui.ctx(), picture, crate::lettered::Fit::Whole)
                .unwrap_or(1.0);
            crate::lettered::show(
                ui,
                picture,
                egui::vec2(edge * ratio, edge),
                crate::lettered::Fit::Whole,
            );
        }
        // centered on the picture by the height the settings took last time
        let tall_id = ui.scope_id().with("picture_box_tall");
        let tall: f32 = ui.data(|d| d.get_temp(tall_id)).unwrap_or(edge);
        let used = ui
            .vertical(|ui| {
                ui.add_space(((edge - tall) / 2.0).max(0.0));
                let start = ui.cursor().min.y;
                changed |= super::show_within(ui, &beside, params, look, top);
                ui.cursor().min.y - start
            })
            .inner;
        if (used - tall).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(tall_id, used));
            ui.ctx().request_repaint();
        }
    });
    ui.horizontal(|ui| {
        for f in fields
            .iter()
            .filter(|f| f.under.as_deref() == Some(UNDER_PICTURE))
        {
            let enabled = f.enabled.as_ref().is_none_or(|w| w.judged(params, top));
            let shown = ui.add_enabled_ui(enabled, |ui| {
                let name = f.label_for(params, top);
                let label = match f.axis {
                    Some(axis) => ui.label(crate::axes::label(name, axis)),
                    None => ui.label(name),
                };
                super::hover(label, f.help.as_ref());
                edit(
                    ui,
                    &f.label,
                    &f.kind,
                    &mut params[&f.key],
                    &Value::Null,
                    look,
                )
            });
            changed |= shown.inner;
            crate::marks::note(ui, &format!("field:{}", f.key), shown.response.rect);
        }
    });
    changed
}

/// A tick drawn as a padlock in its section's title (`x-widget: padlock`): shut is off, so
/// what it guards stays as it is until it is opened.
pub fn is_padlock(f: &Field) -> bool {
    f.kind == Kind::Padlock
}

/// The padlock of a section's `fields`, in its title line, for its settings `params`: a
/// button showing it shut (off) or open (on), with its name; whether it was clicked.
pub fn padlock(ui: &mut egui::Ui, fields: &[Field], params: &mut Value) -> bool {
    let Some(f) = fields.iter().find(|f| is_padlock(f)) else {
        return false;
    };
    let open = params[&f.key].as_bool().unwrap_or(false);
    let (icon, words, tip) = if open {
        (
            "🔓",
            powerwhittle_i18n::tr!("form-padlock-open", name = f.label.clone()),
            powerwhittle_i18n::tr!("form-padlock-open.tooltip"),
        )
    } else {
        (
            "🔒",
            powerwhittle_i18n::tr!("form-padlock-shut", name = f.label.clone()),
            powerwhittle_i18n::tr!("form-padlock-shut.tooltip"),
        )
    };
    let help = f.help.clone().unwrap_or_default();
    let response = ui
        .add(egui::Button::new(format!("{icon} {words}")).selected(open))
        .on_hover_hint(format!("{tip}\n\n{help}"));
    let clicked = response.clicked();
    if clicked {
        params[&f.key] = Value::Bool(!open);
    }
    crate::marks::note(ui, &format!("field:{}", f.key), response.rect);
    clicked
}
