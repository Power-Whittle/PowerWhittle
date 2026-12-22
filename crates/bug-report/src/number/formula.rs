//! A number box's variable list and formula builder. Three ways in, one list: typing a letter
//! at the start of a word opens it under the box, filtered; the ƒ button beside the box opens
//! the builder (the formula, its live result or why it fails, signs to click in, and the
//! whole list); right-click ▸ Insert variable… opens the builder too. Picking an entry puts
//! its name in.

use eframe::egui;
use powerwhittle_i18n::tr;

/// One name a formula may use: the material's letters, the document variables, π and the
/// units, each with what it is and its value as the box shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    /// What goes in the formula: `W`, `depth`, `in`.
    pub name: String,
    /// What it is: "Material width".
    pub what: String,
    /// What it comes to now, in the box's units: "24 in".
    pub value: String,
    /// Other words it is found by while typing: `width`, `x`.
    pub also: Vec<String>,
    /// A unit: offered only straight after a number.
    pub unit: bool,
}

/// How a formula is worked out: the number in the box's units, or why there is none.
pub type Explain<'a> = std::rc::Rc<dyn Fn(&str) -> Result<f64, String> + 'a>;

/// The entries that fit `word`, the word being typed: those whose name or other words start
/// with it (any case), units only `after_number`. None once `word` is a whole name already
/// (as written), so Enter then takes the box.
pub(super) fn fitting<'e>(entries: &'e [Entry], word: &str, after_number: bool) -> Vec<&'e Entry> {
    if word.is_empty() || entries.iter().any(|e| e.name == word) {
        return Vec::new();
    }
    let word = word.to_ascii_lowercase();
    let starts = |s: &str| s.to_ascii_lowercase().starts_with(&word);
    entries
        .iter()
        .filter(|e| !e.unit || after_number)
        .filter(|e| starts(&e.name) || e.also.iter().any(|a| starts(a)))
        .take(12)
        .collect()
}

/// Whether the word being typed at the end of `text` (`word`) comes straight after a number,
/// spaces allowed: `2 i`, `(1+2) m`.
pub(super) fn after_number(text: &str, word: &str) -> bool {
    text[..text.len() - word.len()]
        .trim_end()
        .chars()
        .next_back()
        .is_some_and(|c| c.is_ascii_digit() || c == '.' || c == ')')
}

/// One entry as the typing list shows it: `W · Material width · 24 in`.
pub(super) fn line(e: &Entry) -> String {
    format!("{} · {} · {}", e.name, e.what, e.value)
}

/// The list under a box being typed in: the entries that fit, `pick` highlighted. Where it
/// was drawn goes in `drawn`; the name of the one clicked.
pub(super) fn typing_list(
    ui: &egui::Ui,
    key: egui::Id,
    under: egui::Rect,
    fitting: &[&Entry],
    pick: usize,
    drawn: &mut Option<egui::Rect>,
) -> Option<String> {
    if fitting.is_empty() {
        return None;
    }
    let mut picked = None;
    let area = egui::Area::new(key.with("list"))
        .order(egui::Order::Foreground)
        .fixed_pos(under.left_bottom() + egui::vec2(0.0, 2.0))
        .show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_max_width(ui.spacing().interact_size.x * 7.0);
                for (i, e) in fitting.iter().enumerate() {
                    if ui.selectable_label(i == pick, line(e)).clicked() {
                        picked = Some(e.name.clone());
                    }
                }
            });
        });
    *drawn = Some(area.response.rect);
    picked
}

/// The builder while it is open: the formula, where the cursor was in it, the entry picked
/// in the list, and where it was last drawn (a click outside closes it).
#[derive(Clone, Default)]
struct Building {
    text: String,
    at: Option<usize>,
    picked: Option<usize>,
    focus: bool,
    select_all: bool,
    drawn: Option<egui::Rect>,
    /// The ƒ button's place: clicking it closes the builder, not a click outside.
    button: Option<egui::Rect>,
}

fn building_key(key: egui::Id) -> egui::Id {
    key.with("builder")
}

/// Whether the builder of the box `key` is open.
pub(super) fn is_open(ui: &egui::Ui, key: egui::Id) -> bool {
    ui.data(|d| d.get_temp::<Building>(building_key(key)).is_some())
}

/// Opens the builder of the box `key` on `text`, all of it picked to type over.
pub(super) fn open(ui: &egui::Ui, key: egui::Id, text: String) {
    let state = Building {
        text,
        focus: true,
        select_all: true,
        ..Default::default()
    };
    ui.data_mut(|d| d.insert_temp(building_key(key), state));
    ui.ctx().request_repaint();
}

pub(super) fn close(ui: &egui::Ui, key: egui::Id) {
    ui.data_mut(|d| d.remove::<Building>(building_key(key)));
}

/// The ƒ button beside a box that takes formulas: faint while the box holds a plain number,
/// solid once it holds a formula (`held`). Clicking it opens or closes the builder.
pub(super) fn button(ui: &mut egui::Ui, key: egui::Id, held: Option<&str>) -> egui::Response {
    let words = egui::RichText::new("ƒ").italics();
    let words = if held.is_some() {
        words.strong()
    } else {
        words.weak()
    };
    let hover = match held {
        Some(sum) => tr!("number-box-sum", sum = sum.to_owned()),
        None => tr!("number-box-formula"),
    };
    let response = ui
        .add(egui::Button::new(words).frame(false).small())
        .on_hover_text(hover);
    let place = response.rect;
    ui.data_mut(|d| d.insert_temp(key.with("fx"), Some(place)));
    response
}

/// What a click on a sign button puts in the formula, and what it shows.
const SIGNS: [(&str, &str); 6] = [
    ("+", " + "),
    ("−", " - "),
    ("×", " * "),
    ("÷", " / "),
    ("(", "("),
    (")", ")"),
];

/// `text` with `put` put in at character `at` (the end when `None`); where the cursor goes.
fn put_in(text: &mut String, at: Option<usize>, put: &str) -> usize {
    let chars = text.chars().count();
    let at = at.unwrap_or(chars).min(chars);
    let byte = text.char_indices().nth(at).map_or(text.len(), |(b, _)| b);
    text.insert_str(byte, put);
    at + put.chars().count()
}

/// The builder of the box `key`, when it is open, under `below`: the formula line, its live
/// result in the box's units (`suffix`) or why it fails, the signs, and `entries`. The formula
/// to take, when Use (or Enter) is pressed on one that works out.
pub(super) fn builder(
    ui: &egui::Ui,
    key: egui::Id,
    below: egui::Rect,
    entries: &[Entry],
    explain: &Explain<'_>,
    suffix: &str,
) -> Option<String> {
    let mut state = ui.data(|d| d.get_temp::<Building>(building_key(key)))?;
    state.button = ui
        .data(|d| d.get_temp::<Option<egui::Rect>>(key.with("fx")))
        .flatten();
    let (escaped, entered) = ui.input_mut(|i| {
        (
            i.consume_key(egui::Modifiers::NONE, egui::Key::Escape),
            i.key_pressed(egui::Key::Enter),
        )
    });
    if escaped {
        close(ui, key);
        return None;
    }
    let mut close_it = false;
    let mut take = None;
    let area = egui::Area::new(key.with("builder_area"))
        .order(egui::Order::Foreground)
        .fixed_pos(below.left_bottom() + egui::vec2(0.0, 2.0))
        .show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_width(ui.spacing().interact_size.x * 7.0);
                ui.strong(tr!("number-box-builder-title"));
                let (worked, submitted) = formula_line(ui, key, &mut state, explain, suffix);
                if submitted && entered && worked.is_ok() {
                    take = Some(state.text.trim().to_owned());
                }
                ui.horizontal(|ui| {
                    for (shown, put) in SIGNS {
                        if ui.button(shown).clicked() {
                            state.at = Some(put_in(&mut state.text, state.at, put));
                            state.focus = true;
                        }
                    }
                });
                ui.separator();
                ui.weak(tr!("number-box-builder-hint"));
                let mut insert = list(ui, key, entries, &mut state);
                ui.horizontal(|ui| {
                    let picked = state.picked.and_then(|i| entries.get(i));
                    let put = ui.add_enabled(
                        picked.is_some(),
                        egui::Button::new(tr!("number-box-builder-insert")),
                    );
                    if put.clicked()
                        && let Some(e) = picked
                    {
                        insert = Some(e.name.clone());
                    }
                    let usable = worked.is_ok();
                    let use_it = egui::Button::new(tr!("number-box-builder-use"));
                    if ui.add_enabled(usable, use_it).clicked() {
                        take = Some(state.text.trim().to_owned());
                    }
                    if ui.button(tr!("number-box-builder-cancel")).clicked() {
                        close_it = true;
                    }
                });
                if let Some(name) = insert {
                    state.at = Some(put_in(&mut state.text, state.at, &name));
                    state.focus = true;
                }
            });
        });
    let rect = area.response.rect;
    // a click anywhere else closes it, as a menu does
    let outside = ui.input(|i| {
        i.pointer.any_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !rect.contains(p) && !state.button.is_some_and(|b| b.contains(p)))
    });
    if take.is_some() || close_it || (outside && state.drawn.is_some()) {
        close(ui, key);
        return take;
    }
    state.drawn = Some(rect);
    ui.data_mut(|d| d.insert_temp(building_key(key), state));
    None
}

/// The formula line, red while it fails, and under it what it comes to in the box's units
/// (`suffix`) or why it fails; a name dropped on it goes in at the cursor. Whether it was
/// left this frame (by Enter, said apart).
fn formula_line(
    ui: &mut egui::Ui,
    key: egui::Id,
    state: &mut Building,
    explain: &Explain<'_>,
    suffix: &str,
) -> (Result<f64, String>, bool) {
    let edit_id = key.with("builder_edit");
    let red = !state.text.trim().is_empty() && explain(&state.text).is_err();
    let mut edit = egui::TextEdit::singleline(&mut state.text)
        .id(edit_id)
        .desired_width(f32::INFINITY);
    if red {
        edit = edit.text_color(ui.visuals().error_fg_color);
    }
    let output = edit.show(ui);
    if std::mem::take(&mut state.focus) {
        output.response.request_focus();
        focus_at(ui, edit_id, state);
        state.select_all = false;
    }
    if let Some(range) = output.cursor_range.filter(|_| output.response.has_focus()) {
        state.at = Some(range.primary.index.0);
    }
    let left = output.response.lost_focus();
    // a name dragged from the list goes in where the cursor is
    if let Some(name) = output.response.dnd_release_payload::<String>() {
        state.at = Some(put_in(&mut state.text, state.at, &name));
        state.focus = true;
    }
    let worked = explain(&state.text);
    match &worked {
        Ok(v) => {
            ui.label(format!("= {}{suffix}", super::trimmed_value(*v, Some(6))));
        }
        Err(why) if !state.text.trim().is_empty() => {
            ui.colored_label(ui.visuals().error_fg_color, why);
        }
        Err(_) => {
            ui.weak(tr!("number-box-builder-empty"));
        }
    }
    (worked, left)
}

/// Every entry in a row: its name (clicked to pick, double-clicked or dragged to put in), what
/// it is and its value. The name double-clicked.
fn list(
    ui: &mut egui::Ui,
    key: egui::Id,
    entries: &[Entry],
    state: &mut Building,
) -> Option<String> {
    let mut insert = None;
    egui::ScrollArea::vertical()
        .max_height(ui.spacing().interact_size.y * 8.0)
        .show(ui, |ui| {
            egui::Grid::new(key.with("builder_list"))
                .num_columns(3)
                .striped(true)
                .show(ui, |ui| {
                    for (i, e) in entries.iter().enumerate() {
                        let row = ui
                            .selectable_label(state.picked == Some(i), &e.name)
                            .interact(egui::Sense::drag());
                        row.dnd_set_drag_payload(e.name.clone());
                        if row.clicked() {
                            state.picked = Some(i);
                        }
                        if row.double_clicked() {
                            insert = Some(e.name.clone());
                        }
                        ui.weak(&e.what);
                        ui.label(&e.value);
                        ui.end_row();
                    }
                });
        });
    insert
}

/// The cursor of the formula line put where `state` says: all of it picked, or at `at`.
fn focus_at(ui: &egui::Ui, edit_id: egui::Id, state: &Building) {
    let Some(mut edit) = egui::TextEdit::load_state(ui.ctx(), edit_id) else {
        return;
    };
    let end = state.text.chars().count();
    let to = egui::text::CCursor::new(state.at.unwrap_or(end).min(end));
    let from = if state.select_all {
        egui::text::CCursor::new(0)
    } else {
        to
    };
    edit.cursor
        .set_char_range(Some(egui::text::CCursorRange::two(from, to)));
    edit.store(ui.ctx(), edit_id);
}
