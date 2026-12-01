//! Options ▸ Mouse and Shortcuts: setting any action's shortcut to a key or to the mouse's
//! wheel click and thumb buttons, and which buttons pan the views when held and dragged.

use super::shortcut_groups::{Grouping, ShortcutGroup};
use super::{CutCraftApp, ShortcutCapture};
use crate::shortcut::{
    self, ARROWS_REFUSED, CLICK_REFUSED, CLIPBOARD_REFUSED, Captured, RIGHT_REFUSED, Trigger,
};
use eframe::egui;
use powerwhittle_i18n::tr;
use std::sync::OnceLock;

/// The key of the Options category this page draws under.
pub(super) const CATEGORY: &str = "controls";

/// One action's row in the list.
pub(super) struct Row {
    pub id: String,
    pub label: String,
    pub shortcuts: Vec<Trigger>,
    /// Its shortcuts are set in Options rather than PowerWhittle's own.
    pub changed: bool,
    /// The fold of the list it is in.
    pub group: ShortcutGroup,
}

/// A group, how many actions it holds, and how many of them have a shortcut.
pub(super) type GroupTotal = (ShortcutGroup, usize, usize);

/// Which actions the list shows, by the Show buttons above it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Show {
    #[default]
    All,
    /// Only those with a key or button.
    WithShortcut,
    /// Only those whose shortcuts were changed from PowerWhittle's own.
    Changed,
}

/// What the list is narrowed to, kept while Options is open.
#[derive(Debug, Default)]
pub(super) struct Find {
    /// The words or shortcut typed in the Find box.
    pub search: String,
    pub show: Show,
    /// Press a Key… was pressed: the next key or button goes in the Find box, and runs nothing.
    pub lookup: bool,
    /// Why the last key pressed to look up could not be.
    pub note: Option<&'static str>,
    /// Open All or Close All was pressed: every group opens or folds this frame.
    pub fold: Option<bool>,
}

/// Each action's group, worked out once from the tabs and menus.
fn grouping() -> &'static Grouping {
    static GROUPING: OnceLock<Grouping> = OnceLock::new();
    GROUPING.get_or_init(Grouping::new)
}

/// What the person did in the list, done once the window is drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Edit {
    /// Add: wait for a key or button for this action.
    Start(String),
    /// Stop waiting, changing nothing.
    Cancel,
    Remove(String, Trigger),
    /// Back to PowerWhittle's own shortcuts for this action.
    Reset(String),
    /// Take the clashing shortcut from the other action and give it to this one.
    Move,
    /// Leave the clashing shortcut where it is, and wait for another.
    PickAnother,
}

impl CutCraftApp {
    /// While a shortcut is being set, takes the first key or mouse button pressed for it,
    /// before anything else sees it; any other keys are kept from running anything.
    pub(super) fn capture_shortcut(&mut self, ctx: &egui::Context) {
        if self.shortcut_find.lookup {
            self.look_up_key(ctx);
            return;
        }
        let Some(capture) = &self.capture else {
            return;
        };
        let events = ctx.input(|i| i.events.clone());
        // a clash waits on the person's answer, on the page's buttons
        let got = if capture.clash.is_some() {
            None
        } else {
            shortcut::capture(&events)
        };
        let id = capture.id.clone();
        match got {
            None => {}
            Some(Captured::Cancel) => self.capture = None,
            Some(Captured::Refused(why)) => self.capture_refused(why),
            // a left click with a key held is a click on Close: Close and keep's alone
            Some(Captured::Trigger(Trigger::Mouse(_, egui::PointerButton::Primary)))
                if id != shortcut::CLOSE_KEEP =>
            {
                self.capture_refused(CLICK_REFUSED);
            }
            Some(Captured::Trigger(t)) if id == shortcut::PAN_DRAG => match t {
                // a button held while dragging: the keys held with it don't matter
                Trigger::Mouse(_, b) => {
                    self.offer(ctx, &id, Trigger::Mouse(egui::Modifiers::NONE, b));
                }
                Trigger::Key(_) => self.capture_refused(PAN_NEEDS_A_BUTTON),
            },
            Some(Captured::Trigger(t)) => self.offer(ctx, &id, t),
        }
        swallow_keys(ctx);
    }

    /// Press a Key…: the first key or button pressed goes in the Find box, so the list shows
    /// what it runs; Ctrl+C, Ctrl+X and Ctrl+V too, which come as copy, cut and paste.
    fn look_up_key(&mut self, ctx: &egui::Context) {
        let events = ctx.input(|i| i.events.clone());
        let clipboard = events.iter().find_map(|e| match e {
            egui::Event::Copy => Some("Ctrl+C"),
            egui::Event::Cut => Some("Ctrl+X"),
            egui::Event::Paste(_) => Some("Ctrl+V"),
            _ => None,
        });
        let find = &mut self.shortcut_find;
        if let Some(keys) = clipboard {
            keys.clone_into(&mut find.search);
            find.lookup = false;
        } else {
            match shortcut::capture(&events) {
                None | Some(Captured::Refused(RIGHT_REFUSED)) => {}
                Some(Captured::Cancel) => find.lookup = false,
                Some(Captured::Refused(why)) => {
                    find.note = Some(why);
                    find.lookup = false;
                }
                Some(Captured::Trigger(t)) => {
                    find.search = t.text();
                    find.lookup = false;
                }
            }
        }
        swallow_keys(ctx);
    }

    fn capture_refused(&mut self, why: &'static str) {
        if let Some(c) = &mut self.capture {
            c.refused = Some(why);
        }
    }

    /// `t` pressed for `id`: set it, unless another action has it, which is asked about first.
    fn offer(&mut self, ctx: &egui::Context, id: &str, t: Trigger) {
        let bindings = self.bindings_with(ctx, &self.edited_options().controls.shortcuts);
        if let Some(other) = shortcut::clash(&bindings, t, id) {
            let other = other.to_owned();
            if let Some(c) = &mut self.capture {
                c.clash = Some((t, other));
                c.refused = None;
            }
        } else {
            self.add_shortcut(id, t);
            self.capture = None;
        }
    }

    /// `id`'s shortcuts as they are now: those set in Options, else its own.
    pub(super) fn shortcuts_of(&self, id: &str) -> Vec<Trigger> {
        shortcut::effective(
            self.default_bindings(),
            &self.edited_options().controls.shortcuts,
        )
        .into_iter()
        .filter(|(a, _)| a == id)
        .map(|(_, t)| t)
        .collect()
    }

    /// Sets `id`'s shortcuts in the Options window, used once Apply is pressed; PowerWhittle's
    /// own set is kept as no change.
    fn set_shortcuts(&mut self, id: &str, set: &[Trigger]) {
        let own: Vec<Trigger> = (self.default_bindings().into_iter())
            .filter(|(a, _)| a == id)
            .map(|(_, t)| t)
            .collect();
        let mut edited = self.edited_options().clone();
        let shortcuts = &mut edited.controls.shortcuts;
        if set == own.as_slice() {
            shortcuts.remove(id);
        } else {
            shortcuts.insert(id.to_owned(), set.iter().map(|t| t.text()).collect());
        }
        self.options_edited(edited);
    }

    pub(super) fn add_shortcut(&mut self, id: &str, t: Trigger) {
        let mut set = self.shortcuts_of(id);
        if !set.contains(&t) {
            set.push(t);
        }
        self.set_shortcuts(id, &set);
    }

    pub(super) fn remove_shortcut(&mut self, id: &str, t: Trigger) {
        let mut set = self.shortcuts_of(id);
        set.retain(|s| *s != t);
        self.set_shortcuts(id, &set);
    }

    /// Every action's row, narrowed to those whose name or shortcut has `search` in it;
    /// panning first, then by name.
    pub(super) fn shortcut_rows(&self, search: &str) -> Vec<Row> {
        self.shortcut_rows_showing(search, Show::All)
    }

    /// [`Self::shortcut_rows`], narrowed by the Show buttons too. A whole shortcut typed
    /// (Ctrl+S) finds only the action with it; part of one (Ctrl+S…) every shortcut it starts.
    pub(super) fn shortcut_rows_showing(&self, search: &str, show: Show) -> Vec<Row> {
        let all = shortcut::effective(
            self.default_bindings(),
            &self.edited_options().controls.shortcuts,
        );
        let search = search.trim().to_lowercase();
        let whole =
            !search.is_empty() && all.iter().any(|(_, t)| t.text().to_lowercase() == search);
        let keys_match = |t: &Trigger| {
            let text = t.text().to_lowercase();
            if whole {
                text == search
            } else {
                text.starts_with(&search)
            }
        };
        let changed_ones = &self.edited_options().controls.shortcuts;
        self.shortcut_actions()
            .into_iter()
            .map(|(id, label)| {
                let shortcuts: Vec<Trigger> = (all.iter())
                    .filter(|(a, _)| *a == id)
                    .map(|(_, t)| *t)
                    .collect();
                let changed = changed_ones.contains_key(&id);
                let group = grouping().of(&id);
                Row {
                    id,
                    label,
                    shortcuts,
                    changed,
                    group,
                }
            })
            .filter(|r| match show {
                Show::All => true,
                Show::WithShortcut => !r.shortcuts.is_empty(),
                Show::Changed => r.changed,
            })
            .filter(|r| {
                search.is_empty()
                    || starts_a_word(&r.label, &search)
                    || r.shortcuts.iter().any(keys_match)
            })
            .collect()
    }

    /// What the list shows now: the rows the Find box and Show leave, each group's actions
    /// and shortcuts in all, and the shortcut typed when nothing runs it.
    pub(super) fn shortcut_list_state(&self) -> (Vec<Row>, Vec<GroupTotal>, Option<String>) {
        let find = &self.shortcut_find;
        let rows = self.shortcut_rows_showing(&find.search, find.show);
        let every = self.shortcut_rows("");
        let totals = (ShortcutGroup::ALL.into_iter())
            .map(|g| {
                let of: Vec<&Row> = every.iter().filter(|r| r.group == g).collect();
                let keyed = of.iter().filter(|r| !r.shortcuts.is_empty()).count();
                (g, of.len(), keyed)
            })
            .collect();
        (rows, totals, self.shortcut_free(&find.search))
    }

    /// The shortcut `search` names, written as the list writes it, when no action has it;
    /// `None` for words that are no shortcut, or a shortcut in use.
    pub(super) fn shortcut_free(&self, search: &str) -> Option<String> {
        let t = shortcut::parse_trigger(&title_case(search.trim()))?;
        let all = shortcut::effective(
            self.default_bindings(),
            &self.edited_options().controls.shortcuts,
        );
        (!all.iter().any(|(_, used)| *used == t)).then(|| t.text())
    }

    /// Reset: `id` back to PowerWhittle's own shortcuts. One another action has taken since is
    /// asked about first, as adding it would be ("already runs … Move it here?"); until
    /// then `id` keeps the rest of its own.
    fn reset_shortcuts(&mut self, id: &str) {
        let own: Vec<Trigger> = (self.default_bindings().into_iter())
            .filter(|(a, _)| a == id)
            .map(|(_, t)| t)
            .collect();
        let others: Vec<(String, Trigger)> = shortcut::effective(
            self.default_bindings(),
            &self.edited_options().controls.shortcuts,
        )
        .into_iter()
        .filter(|(a, _)| a != id)
        .collect();
        let clash = own
            .iter()
            .find_map(|&t| shortcut::clash(&others, t, id).map(|other| (t, other.to_owned())));
        let Some((taken, other)) = clash else {
            let mut edited = self.edited_options().clone();
            edited.controls.shortcuts.remove(id);
            self.options_edited(edited);
            return;
        };
        let free: Vec<Trigger> = (own.iter().copied())
            .filter(|&t| shortcut::clash(&others, t, id).is_none())
            .collect();
        self.set_shortcuts(id, &free);
        self.capture = Some(ShortcutCapture {
            id: id.to_owned(),
            refused: None,
            clash: Some((taken, other)),
        });
    }

    /// Does what the person did in the list.
    pub(super) fn apply_shortcut_edit(&mut self, edit: Edit) {
        match edit {
            Edit::Start(id) => {
                self.capture = Some(ShortcutCapture {
                    id,
                    refused: None,
                    clash: None,
                });
            }
            Edit::Cancel => self.capture = None,
            Edit::Remove(id, t) => self.remove_shortcut(&id, t),
            Edit::Reset(id) => self.reset_shortcuts(&id),
            Edit::Move => {
                if let Some(ShortcutCapture {
                    id,
                    clash: Some((t, other)),
                    ..
                }) = self.capture.take()
                {
                    self.remove_shortcut(&other, t);
                    self.add_shortcut(&id, t);
                }
            }
            Edit::PickAnother => {
                if let Some(c) = &mut self.capture {
                    c.clash = None;
                }
            }
        }
    }
}

/// Whether `search` (lower case) starts a word of `label`: "pan" finds Pan, not Convert
/// Span.
fn starts_a_word(label: &str, search: &str) -> bool {
    format!(" {}", label.to_lowercase()).contains(&format!(" {search}"))
}

/// Each `+`-joined part of `text` with a capital first letter, as shortcuts are written:
/// "ctrl+shift+b" is Ctrl+Shift+B.
fn title_case(text: &str) -> String {
    (text.split('+').map(|part| {
        let mut chars = part.trim().chars();
        chars.next().map_or_else(String::new, |first| {
            first.to_uppercase().chain(chars).collect()
        })
    }))
    .collect::<Vec<_>>()
    .join("+")
}

/// Keeps the keys pressed while a shortcut is set or looked up from running anything.
fn swallow_keys(ctx: &egui::Context) {
    ctx.input_mut(|i| {
        i.events.retain(|e| {
            !matches!(
                e,
                egui::Event::Key { .. }
                    | egui::Event::Text(_)
                    | egui::Event::Copy
                    | egui::Event::Cut
                    | egui::Event::Paste(_)
            )
        });
    });
}

/// Why a key can't pan.
const PAN_NEEDS_A_BUTTON: &str = "Panning is done by holding a mouse button and dragging, so \
    it needs a button: press the wheel, or a thumb button.";

/// What the list says while it waits for a key or button.
const WAITING: &str = "Press a key (with Ctrl, Alt or Shift if you like: Shift+M is a \
    shortcut of its own, apart from M) or a mouse button: the wheel, or a thumb button. Esc \
    stops.";

/// What the list draws: the rows the Find box and Show leave, how many each group holds in
/// all, the shortcut typed when nothing runs it, and whether it is folded into groups.
pub(super) struct List<'a> {
    pub rows: &'a [Row],
    /// Each group's actions, and how many of them have a shortcut, before any narrowing.
    pub totals: &'a [GroupTotal],
    pub free: Option<&'a str>,
    pub grouped: bool,
}

/// The Find box, Press a Key…, and the Show buttons, pinned above the list.
pub(super) fn find_bar(ui: &mut egui::Ui, find: &mut Find, grouped: bool) {
    ui.add_space(ui.spacing().item_spacing.y);
    ui.strong(tr!("shortcuts-page-shortcuts"));
    ui.label(tr!("shortcuts-page-press-add-beside-an-action"));
    ui.horizontal(|ui| {
        ui.label(tr!("shortcuts-page-find"));
        ui.add(
            egui::TextEdit::singleline(&mut find.search)
                .hint_text(tr!("shortcuts-page-an-action-or-a-shortcut")),
        );
        if !find.search.is_empty()
            && ui
                .button("×")
                .on_hover_text(tr!("shortcuts-page-clear"))
                .clicked()
        {
            find.search.clear();
        }
        if find.lookup {
            if ui.button(tr!("shortcuts-page-cancel")).clicked() {
                find.lookup = false;
            }
        } else if ui
            .button(tr!("shortcuts-page-press-a-key"))
            .on_hover_text(tr!("shortcuts-page-press-a-key.tooltip"))
            .clicked()
        {
            find.lookup = true;
            find.note = None;
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.label(tr!("shortcuts-page-show"));
        ui.selectable_value(&mut find.show, Show::All, tr!("shortcuts-page-show-all"));
        ui.selectable_value(
            &mut find.show,
            Show::WithShortcut,
            tr!("shortcuts-page-show-with-shortcut"),
        );
        ui.selectable_value(
            &mut find.show,
            Show::Changed,
            tr!("shortcuts-page-show-changed"),
        );
        if grouped {
            ui.separator();
            if ui.button(tr!("shortcuts-page-open-all")).clicked() {
                find.fold = Some(true);
            }
            if ui.button(tr!("shortcuts-page-close-all")).clicked() {
                find.fold = Some(false);
            }
        }
    });
    if find.lookup {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            tr!("shortcuts-page-press-it-now"),
        );
    } else if let Some(why) = find.note {
        ui.colored_label(ui.visuals().warn_fg_color, refused_words(why));
    }
}

/// The list of shortcuts, each action with its shortcuts, an Add button and a Reset button
/// where it was changed; folded into groups, or in one list. `label_of` names actions by id,
/// for a clash.
pub(super) fn show(
    ui: &mut egui::Ui,
    list: &List,
    capture: Option<&ShortcutCapture>,
    find: &mut Find,
    label_of: &dyn Fn(&str) -> String,
) -> Option<Edit> {
    let mut edit = None;
    let search = find.search.trim().to_lowercase();
    let narrowed = !search.is_empty() || find.show != Show::All;
    if let Some(keys) = list.free {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            tr!("shortcuts-page-free", keys = keys),
        );
    } else if list.rows.is_empty() {
        ui.weak(tr!("shortcuts-page-nothing-matches"));
    }
    if !list.grouped {
        let rows: Vec<&Row> = list.rows.iter().collect();
        rows_ui(ui, &rows, capture, &search, label_of, &mut edit);
        return edit;
    }
    let fold = find.fold.take();
    for group in ShortcutGroup::ALL {
        let rows: Vec<&Row> = list.rows.iter().filter(|r| r.group == group).collect();
        if rows.is_empty() {
            continue;
        }
        let (actions, keys) = (list.totals.iter())
            .find(|(g, ..)| *g == group)
            .map_or((rows.len(), 0), |&(_, a, k)| (a, k));
        let count = if narrowed {
            tr!(
                "shortcuts-page-group-matches",
                shown = rows.len(),
                actions = actions
            )
        } else {
            tr!("shortcuts-page-group-count", actions = actions, keys = keys)
        };
        // narrowed, the groups with matches open on their own, and fold back after
        let id = ui.make_persistent_id(("shortcut_group", group, narrowed));
        let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
            ui.ctx(),
            id,
            narrowed || group == ShortcutGroup::View,
        );
        if let Some(open) = fold {
            state.set_open(open);
        }
        let mut toggle = false;
        state
            .show_header(ui, |ui| {
                let name = egui::RichText::new(tr!(group.key())).strong();
                toggle = ui
                    .add(egui::Label::new(name).sense(egui::Sense::click()))
                    .clicked();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.weak(count);
                });
            })
            .body(|ui| rows_ui(ui, &rows, capture, &search, label_of, &mut edit));
        if toggle
            && let Some(mut state) = egui::collapsing_header::CollapsingState::load(ui.ctx(), id)
        {
            state.toggle(ui);
            state.store(ui.ctx());
        }
    }
    edit
}

/// Each action's name in a column of its own, its shortcuts and buttons beside it, going
/// on to another line there when they don't fit rather than breaking a shortcut's name; the
/// words found marked in its name.
fn rows_ui(
    ui: &mut egui::Ui,
    rows: &[&Row],
    capture: Option<&ShortcutCapture>,
    search: &str,
    label_of: &dyn Fn(&str) -> String,
    edit: &mut Option<Edit>,
) {
    let name_width = ui
        .available_width()
        .min(LABEL_WIDTH * ui.spacing().interact_size.x);
    for (n, row) in rows.iter().enumerate() {
        let frame = if n % 2 == 0 {
            egui::Frame::new().fill(ui.visuals().faint_bg_color)
        } else {
            egui::Frame::new()
        };
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let height = ui.spacing().interact_size.y;
                ui.allocate_ui_with_layout(
                    egui::vec2(name_width, height),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.set_min_width(name_width);
                        let name = marked(ui, &row.label, search);
                        ui.add(egui::Label::new(name).truncate());
                    },
                );
                ui.horizontal_wrapped(|ui| {
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                    if let Some(e) = row_buttons(ui, row, capture) {
                        *edit = Some(e);
                    }
                });
            });
            if let Some(c) = capture.filter(|c| c.id == row.id) {
                waiting_note(ui, c, label_of, edit);
            }
        });
    }
}

/// Where `search` (lower case) starts a word of `label`, as a byte range of `label`; `None`
/// where it doesn't, or where lower case changes the name's length.
fn found_in(label: &str, search: &str) -> Option<std::ops::Range<usize>> {
    let lower = label.to_lowercase();
    if search.is_empty() || lower.len() != label.len() {
        return None;
    }
    let at = (0..lower.len()).find(|&i| {
        lower.is_char_boundary(i)
            && (i == 0 || lower[..i].ends_with(' '))
            && lower[i..].starts_with(search)
    })?;
    Some(at..at + search.len())
}

/// `label` with the words `search` found in it marked, as the Find box found them.
fn marked(ui: &egui::Ui, label: &str, search: &str) -> egui::WidgetText {
    let Some(found) = found_in(label, search) else {
        return label.into();
    };
    let font = egui::TextStyle::Body.resolve(ui.style());
    let plain = egui::TextFormat::simple(font.clone(), ui.visuals().text_color());
    let mark = egui::TextFormat {
        background: ui.visuals().selection.bg_fill,
        color: ui.visuals().strong_text_color(),
        ..egui::TextFormat::simple(font, ui.visuals().text_color())
    };
    let mut job = egui::text::LayoutJob::default();
    job.append(&label[..found.start], 0.0, plain.clone());
    job.append(&label[found.clone()], 0.0, mark);
    job.append(&label[found.end..], 0.0, plain);
    job.into()
}

/// A row's shortcuts, each with × to take it away, then Add… (Cancel while waiting) and
/// Reset where it was changed.
fn row_buttons(ui: &mut egui::Ui, row: &Row, capture: Option<&ShortcutCapture>) -> Option<Edit> {
    let mut edit = None;
    if row.shortcuts.is_empty() {
        ui.weak(tr!("shortcuts-page-none"));
    }
    for t in &row.shortcuts {
        if ui
            .button(format!("{}  ×", t.text()))
            .on_hover_text(tr!("shortcuts-page-take-this-shortcut-away"))
            .clicked()
        {
            edit = Some(Edit::Remove(row.id.clone(), *t));
        }
    }
    if capture.is_some_and(|c| c.id == row.id) {
        if ui.button(tr!("shortcuts-page-cancel")).clicked() {
            edit = Some(Edit::Cancel);
        }
    } else if ui
        .button(tr!("shortcuts-page-add"))
        .on_hover_text(tr!("shortcuts-page-then-press-the-key-or"))
        .clicked()
    {
        edit = Some(Edit::Start(row.id.clone()));
    }
    if row.changed
        && ui
            .button(tr!("shortcuts-page-reset"))
            .on_hover_text(tr!("shortcuts-page-back-to-cut-craft-s"))
            .clicked()
    {
        edit = Some(Edit::Reset(row.id.clone()));
    }
    edit
}

/// How wide the actions' names are, in the theme's control widths.
const LABEL_WIDTH: f32 = 4.0;

/// Under the row waiting for a shortcut: what to press, or why the last press was not
/// taken, or which action already has it and what to do about that.
fn waiting_note(
    ui: &mut egui::Ui,
    c: &ShortcutCapture,
    label_of: &dyn Fn(&str) -> String,
    edit: &mut Option<Edit>,
) {
    if let Some((t, other)) = &c.clash {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            powerwhittle_i18n::tr!(
                "shortcuts-page-already-runs",
                keys = t.text(),
                action = label_of(other)
            ),
        );
        ui.horizontal(|ui| {
            if ui.button(tr!("shortcuts-page-move-it-here")).clicked() {
                *edit = Some(Edit::Move);
            }
            if ui.button(tr!("shortcuts-page-pick-another")).clicked() {
                *edit = Some(Edit::PickAnother);
            }
        });
        return;
    }
    if let Some(why) = c.refused {
        ui.colored_label(ui.visuals().warn_fg_color, refused_words(why));
    } else {
        ui.colored_label(ui.visuals().warn_fg_color, t!(WAITING));
    }
}

/// Why a key or button can't be a shortcut, in the language in use.
fn refused_words(why: &str) -> String {
    match why {
        ARROWS_REFUSED => t!(ARROWS_REFUSED),
        CLIPBOARD_REFUSED => t!(CLIPBOARD_REFUSED),
        RIGHT_REFUSED => t!(RIGHT_REFUSED),
        CLICK_REFUSED => tr!("shortcuts-page-click-refused"),
        PAN_NEEDS_A_BUTTON => t!(PAN_NEEDS_A_BUTTON),
        _ => why.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_found_are_marked_where_they_start_a_word() {
        assert_eq!(found_in("Zoom to Drawing", "draw"), Some(8..12));
        assert_eq!(found_in("Zoom to Drawing", "zoom"), Some(0..4));
        assert_eq!(found_in("Convert Span to Arc", "pan"), None);
        assert_eq!(found_in("Zoom", ""), None);
    }

    #[test]
    fn a_shortcut_typed_in_lower_case_reads_as_one() {
        assert_eq!(title_case("ctrl+shift+b"), "Ctrl+Shift+B");
        assert_eq!(title_case("f5"), "F5");
        assert_eq!(title_case(" del "), "Del");
    }

    #[test]
    fn the_search_finds_words_by_their_start() {
        assert!(starts_a_word("Pan (hold and drag)", "pan"));
        assert!(starts_a_word("Zoom to Drawing", "zoom to"));
        assert!(starts_a_word("Zoom to Drawing", "draw"));
        assert!(!starts_a_word("Convert Span to Arc", "pan"));
    }
}
