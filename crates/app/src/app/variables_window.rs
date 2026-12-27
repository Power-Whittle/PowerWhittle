//! Document Variables as a spreadsheet: a row for each variable with its name, its formula
//! (a number, or a sum of numbers, the material and other variables) and the value it
//! comes to now, worked out as it is typed. A row in trouble says why in its value; the
//! rest still show theirs. The job takes the variables (one undo step, through the
//! Document Variables command) once every row works out, each time a box is left or Enter
//! pressed, or a row is added or deleted. Renaming a variable renames it in the formulas
//! that use it. Above them, grayed and read only, the names every formula has already: the
//! material's thickness, width and height (from Job Setup, in the job's units) and π, each with
//! its letters.

use super::{CutCraftApp, egui, trimmed};
use powerwhittle_core::calc;
use powerwhittle_core::document::Document;
use powerwhittle_i18n::tr;
use std::collections::BTreeMap;

/// One row as it is being typed.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub name: String,
    pub formula: String,
    /// Its name as the job has it, so a rename can be carried into the formulas using it;
    /// none for a row added here and not yet taken.
    pub was: Option<String>,
}

/// The rows while the window is open.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Draft {
    pub rows: Vec<Row>,
    /// The box to give the keys to next frame: a row's name (`false`) or formula (`true`).
    focus: Option<(usize, bool)>,
    /// The job's variables and sums when these rows were read from it: when the job's differ
    /// (an undo, the Web API), the rows are read again.
    seen: (BTreeMap<String, f64>, BTreeMap<String, String>),
}

impl Draft {
    /// The job's variables, each with what was typed for it.
    pub(crate) fn of(doc: &Document) -> Self {
        let mut rows: Vec<Row> = doc
            .variables
            .iter()
            .map(|(name, value)| Row {
                name: name.clone(),
                formula: doc
                    .variable_sums
                    .get(name)
                    .cloned()
                    .unwrap_or_else(|| trimmed(*value)),
                was: Some(name.clone()),
            })
            .collect();
        // by name, whatever the case: A, depth, pocket, X
        rows.sort_by_key(|r| r.name.to_ascii_lowercase());
        Self {
            rows,
            focus: None,
            seen: (doc.variables.clone(), doc.variable_sums.clone()),
        }
    }

    /// Each row renamed here: what it was, what it is now.
    fn renames(&self) -> Vec<(&str, &str)> {
        self.rows
            .iter()
            .filter_map(|r| {
                let was = r.was.as_deref()?;
                let now = r.name.trim();
                (was != now && valid_name(now)).then_some((was, now))
            })
            .collect()
    }

    /// The rows with every rename carried into the formulas: a formula using `depth` uses
    /// `cut` once `depth` is renamed `cut`.
    pub(crate) fn renamed(&self) -> Vec<(String, String)> {
        let renames = self.renames();
        let renames: Vec<(&str, &str)> = renames.iter().map(|(w, n)| (*w, *n)).collect();
        self.rows
            .iter()
            .map(|r| {
                (
                    r.name.trim().to_owned(),
                    rename_in(r.formula.trim(), &renames),
                )
            })
            .collect()
    }

    /// What each row comes to, in order, or why it does not.
    pub(crate) fn worked(&self, doc: &Document) -> Vec<Result<f64, String>> {
        let rows = self.renamed();
        let mut sums = BTreeMap::new();
        let mut name_trouble = vec![None; rows.len()];
        for (i, (name, formula)) in rows.iter().enumerate() {
            name_trouble[i] = if !valid_name(name) {
                Some(tr!("variables-bad-name"))
            } else if calc::is_taken(name) {
                Some(tr!("variables-taken-name", name = name.clone()))
            } else if rows[..i].iter().any(|(n, _)| n.eq_ignore_ascii_case(name)) {
                Some(tr!("variables-twice", name = name.clone()))
            } else {
                sums.insert(name.clone(), formula.clone());
                None
            };
        }
        let worked = calc::resolve_each(&sums, &doc.sum_material());
        rows.iter()
            .zip(name_trouble)
            .map(|((name, _), trouble)| match trouble {
                Some(why) => Err(why),
                None => worked
                    .get(name)
                    .cloned()
                    .unwrap_or_else(|| Err(String::new())),
            })
            .collect()
    }

    /// The Document Variables settings these rows make, when every row works out.
    pub(crate) fn params(&self, doc: &Document) -> Option<serde_json::Value> {
        if self.worked(doc).iter().any(Result::is_err) {
            return None;
        }
        let variables: Vec<serde_json::Value> = self
            .renamed()
            .into_iter()
            .map(|(name, value)| serde_json::json!({ "name": name, "value": value }))
            .collect();
        // toolpath boxes holding a sum of a renamed one follow it
        let renames = self.renames();
        Some(serde_json::json!({ "variables": variables, "renames": renames }))
    }
}

/// Whether `name` can name a variable: a letter, then letters, digits or _.
fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub(crate) use powerwhittle_core::calc::rename_in;

/// A name every formula has without being made: the material's or π.
struct BuiltIn {
    name: &'static str,
    /// Its letters, and which of them a variable of the job's has taken.
    note: String,
    value: f64,
    tooltip: String,
}

/// The material's names and π, as they stand in `doc` now.
fn built_ins(doc: &Document) -> Vec<BuiltIn> {
    let material = doc.sum_material();
    let material_tip = tr!("variables-material.tooltip");
    let pi_tip = tr!("variables-pi.tooltip");
    [
        (
            "thickness",
            &["T", "Z"][..],
            material.thickness,
            &material_tip,
        ),
        ("width", &["W", "X"][..], material.width, &material_tip),
        ("height", &["H", "Y"][..], material.height, &material_tip),
        ("pi", &["P"][..], std::f64::consts::PI, &pi_tip),
    ]
    .into_iter()
    .map(|(name, letters, value, tooltip)| BuiltIn {
        name,
        note: letters_note(letters, doc),
        value,
        tooltip: tooltip.clone(),
    })
    .collect()
}

/// `also T or Z`; a letter one of the job's variables has (in any case) means that variable
/// in a formula, and says so instead.
fn letters_note(letters: &[&str], doc: &Document) -> String {
    let yours = |l: &&str| doc.variables.keys().any(|n| n.eq_ignore_ascii_case(l));
    let free: Vec<&str> = letters.iter().filter(|l| !yours(l)).copied().collect();
    let taken = (letters.iter().filter(|l| yours(l)))
        .map(|l| tr!("variables-letter-yours", letter = l.to_string()));
    let also = match free[..] {
        [] => None,
        [a] => Some(tr!("variables-letters-one", a = a.to_owned())),
        [a, b, ..] => Some(tr!(
            "variables-letters-two",
            a = a.to_owned(),
            b = b.to_owned()
        )),
    };
    also.into_iter()
        .chain(taken)
        .reduce(|first, second| tr!("variables-letters-join", first = first, second = second))
        .unwrap_or_default()
}

impl CutCraftApp {
    /// Design ▸ Document Variables: the spreadsheet, opened on the job's variables.
    pub(super) fn open_variables(&mut self) {
        self.variables_window = Some(Draft::of(&self.doc));
    }

    /// The Document Variables window, while it is open.
    pub(super) fn variables_window(&mut self, ctx: &egui::Context) {
        let Some(mut draft) = self.variables_window.take() else {
            return;
        };
        // an undo, or the Web API, changed them: show the job's as they are now
        if draft.seen != (self.doc.variables.clone(), self.doc.variable_sums.clone()) {
            draft = Draft::of(&self.doc);
        }
        let mut open = true;
        let mut take = false;
        let units = self.doc.job.units;
        egui::Window::new(tr!("variables-title"))
            .id(egui::Id::unique("document_variables"))
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .min_width(ui_width(ctx))
            .show(ctx, |ui| {
                powerwhittle_bug_report::mark(ui, "Document Variables");
                take = grid(ui, &mut draft, &self.doc, units);
            });
        if take && let Some(params) = draft.params(&self.doc) {
            if let Err(e) = self.apply("document_variables", &params) {
                self.status.set_message(&e);
            } else {
                // renames are now the job's own
                let focus = draft.focus;
                draft = Draft::of(&self.doc);
                draft.focus = focus;
            }
        }
        self.variables_window = open.then_some(draft);
    }
}

/// The window's width to start with: room for a long formula.
fn ui_width(ctx: &egui::Context) -> f32 {
    ctx.global_style().spacing.interact_size.x * 10.5
}

/// The grid's Material rows, grayed and read only: each built-in name, its letters and what it
/// comes to now, its value `value_size` as the variables' values are.
fn built_in_rows(ui: &mut egui::Ui, doc: &Document, value_size: [f32; 2]) {
    let heading = egui::RichText::new(tr!("variables-material"))
        .weak()
        .italics();
    ui.label(heading)
        .on_hover_text(tr!("variables-material.tooltip"));
    ui.end_row();
    for b in built_ins(doc) {
        ui.label(egui::RichText::new(b.name).weak())
            .on_hover_text(&b.tooltip);
        ui.label(egui::RichText::new(b.note).weak())
            .on_hover_text(&b.tooltip);
        let value = egui::RichText::new(trimmed(b.value)).monospace().weak();
        ui.add_sized(value_size, egui::Label::new(value))
            .on_hover_text(&b.tooltip);
        ui.end_row();
    }
}

/// The rows, the Add Variable button and the hint. Whether the job should take them now.
fn grid(
    ui: &mut egui::Ui,
    draft: &mut Draft,
    doc: &Document,
    units: powerwhittle_core::document::Units,
) -> bool {
    let mut take = false;
    let worked = draft.worked(doc);
    let focus = draft.focus.take();
    let row_height = ui.spacing().interact_size.y;
    let name_width = ui.spacing().interact_size.x * 2.6;
    let formula_width = ui.spacing().interact_size.x * 5.0;
    let value_width = ui.spacing().interact_size.x * 1.8;
    // as wide as its columns even with no rows yet
    ui.set_min_width(name_width + formula_width + value_width + ui.spacing().interact_size.x * 2.0);
    let mut delete = None;
    egui::Grid::new("variables_grid")
        .striped(true)
        .num_columns(4)
        .spacing([ui.spacing().item_spacing.x * 2.0, 4.0])
        .show(ui, |ui| {
            ui.strong(tr!("variables-name"));
            ui.strong(tr!("variables-formula"));
            ui.strong(tr!("variables-value", units = units_word(units)));
            ui.label("");
            ui.end_row();
            built_in_rows(ui, doc, [value_width, row_height]);
            for (i, row) in draft.rows.iter_mut().enumerate() {
                let name = ui.add_sized(
                    [name_width, row_height],
                    egui::TextEdit::singleline(&mut row.name).hint_text(tr!("variables-name-hint")),
                );
                let formula = ui.add_sized(
                    [formula_width, row_height],
                    egui::TextEdit::singleline(&mut row.formula)
                        .hint_text(tr!("variables-formula-hint")),
                );
                match focus {
                    Some((at, false)) if at == i => name.request_focus(),
                    Some((at, true)) if at == i => formula.request_focus(),
                    _ => {}
                }
                let entered = ui.input(|k| k.key_pressed(egui::Key::Enter));
                // Enter on a name goes on to its formula, as a spreadsheet's does
                if name.lost_focus() && entered {
                    draft.focus = Some((i, true));
                }
                take |= name.lost_focus() || formula.lost_focus();
                match &worked[i] {
                    Ok(value) => {
                        ui.add_sized(
                            [value_width, row_height],
                            egui::Label::new(egui::RichText::new(trimmed(*value)).monospace()),
                        );
                    }
                    Err(why) => {
                        ui.add_sized(
                            [value_width, row_height],
                            egui::Label::new(
                                egui::RichText::new(tr!("variables-trouble"))
                                    .color(ui.visuals().error_fg_color),
                            ),
                        )
                        .on_hover_text(why);
                    }
                }
                if ui
                    .small_button("×")
                    .on_hover_text(tr!("variables-delete.tooltip"))
                    .clicked()
                {
                    delete = Some(i);
                }
                ui.end_row();
            }
        });
    if let Some(i) = delete {
        draft.rows.remove(i);
        take = true;
    }
    ui.add_space(4.0);
    if ui
        .button(tr!("variables-add"))
        .on_hover_text(tr!("variables-add.tooltip"))
        .clicked()
    {
        draft.rows.push(Row {
            name: String::new(),
            formula: String::new(),
            was: None,
        });
        draft.focus = Some((draft.rows.len() - 1, false));
    }
    // why nothing is taken yet, where a row is in trouble
    if let Some(why) = worked.iter().find_map(|w| w.as_ref().err()) {
        ui.colored_label(ui.visuals().error_fg_color, tr!("variables-waiting"))
            .on_hover_text(why);
    }
    ui.weak(tr!("variables-hint"));
    take
}

/// The job's units as the value column's heading says them.
fn units_word(units: powerwhittle_core::document::Units) -> String {
    match units {
        powerwhittle_core::document::Units::Mm => "mm".into(),
        powerwhittle_core::document::Units::Inch => "in".into(),
    }
}

#[cfg(test)]
mod tests;
