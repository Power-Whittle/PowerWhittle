//! Every number box in PowerWhittle: a value to type in, with small up and down buttons on its
//! right that nudge it a step at a time (held down, they keep going). Dragging sideways on
//! the value still changes it too. Kept here, the one egui crate every window shares, so each
//! form's numbers look and work the same.

use std::ops::RangeInclusive;

use eframe::egui;
use eframe::egui::emath::Numeric;

mod formula;

pub use formula::{Entry, Explain};

/// How long a button is held before it starts repeating, and how often it then repeats (s).
const REPEAT_AFTER: f64 = 0.4;
const REPEAT_EVERY: f64 = 0.06;

/// What the status bar says over the value itself.
pub const VALUE_HINT: &str =
    "Type a number, click the arrows on the right to nudge it, or drag sideways";

/// How much one click of an arrow changes a value shown with `unit` (as typed after the
/// number, " mm" or "in/min"): a step that means something in that unit. `integer` values
/// never step by less than 1.
pub fn step_for(unit: &str, integer: bool) -> f64 {
    let step: f64 = match unit.trim().to_lowercase().as_str() {
        "mm" | "px" | "×" | "x" | "m/min" | "inches/sec" | "in/sec" | "in/s" => 0.1,
        "in" | "inch" | "inches" | "\"" => 0.01,
        "mm/min" => 100.0,
        "mm/sec" | "mm/s" | "frames/s" | "µm" | "%" | "°" | "deg" | "s" | "sec" | "min"
        | "days" => 1.0,
        "inches/min" | "in/min" => 5.0,
        "feet/min" | "ft/min" => 0.5,
        "rpm" | "r.p.m." => 1000.0,
        "mb" => 10.0,
        _ if integer => 1.0,
        _ => 0.1,
    };
    if integer { step.max(1.0).round() } else { step }
}

/// `value` moved one `step` up (or down), kept in `range`, without the float dust that adding
/// tenths leaves (6.35 + 0.1 is 6.45, not 6.449999). A value between steps goes to the next
/// step first: 5 mm shown in inches (0.19685 in) goes up to 0.2 in, never 0.20685 in, so a
/// value converted from the other unit is not carried, slightly off, into every click.
pub fn nudged(value: f64, step: f64, up: bool, range: &RangeInclusive<f64>) -> f64 {
    let steps = value / step;
    let on_a_step = (steps - steps.round()).abs() < 1e-6;
    let moved = match (on_a_step, up) {
        (true, true) => value + step,
        (true, false) => value - step,
        (false, true) => steps.ceil() * step,
        (false, false) => steps.floor() * step,
    };
    let clean = (moved * 1e9).round() / 1e9;
    let clean = if clean.is_finite() { clean } else { moved };
    clean.clamp(*range.start(), *range.end())
}

/// Reads typed text as a number.
type Parser<'a> = Box<dyn 'a + Fn(&str) -> Option<f64>>;

/// What a box with no reader of its own takes as typed: a plain number (spaces ignored, `−`
/// read as a minus), a fraction (`1/4`) or a whole number and a fraction (`1 1/4`), as rulers
/// and bit sizes are written. `None` for anything else.
pub fn read_number(text: &str) -> Option<f64> {
    let text = text.trim().replace('\u{2212}', "-");
    let plain = |t: &str| -> Option<f64> {
        let t: String = t.chars().filter(|c| !c.is_whitespace()).collect();
        t.parse::<f64>().ok().filter(|n| n.is_finite())
    };
    let Some((top, bottom)) = text.split_once('/') else {
        return plain(&text);
    };
    // the whole number, if any, is the word before the fraction's top
    let (whole, top) = match top.trim().rsplit_once(char::is_whitespace) {
        Some((whole, top)) => (Some(plain(whole)?), top),
        None => (None, top),
    };
    let fraction = plain(top)? / plain(bottom)?;
    if !fraction.is_finite() {
        return None;
    }
    Some(match whole {
        Some(w) if w.is_sign_negative() => w - fraction,
        Some(w) => w + fraction,
        None => fraction,
    })
}

/// A number box with up and down buttons; use it as [`egui::DragValue`] is used.
#[must_use = "add it to a ui with `ui.add(...)`"]
pub struct Number<'a, N: Numeric> {
    value: &'a mut N,
    range: RangeInclusive<f64>,
    speed: Option<f64>,
    prefix: String,
    suffix: String,
    max_decimals: Option<usize>,
    fixed_decimals: Option<usize>,
    step: Option<f64>,
    parser: Option<Parser<'a>>,
    trim_zeros: bool,
    name: String,
    assist: Option<Assist<'a>>,
    /// A box that takes formulas: how one is worked out, or why it cannot be.
    explain: Option<Explain<'a>>,
}

/// Help while a formula is typed in a box ([`Number::assist`]): what was typed in it before,
/// the names a formula may use (the variable list, offered as a letter is typed and in the
/// builder), and where what is typed is told.
pub struct Assist<'a> {
    /// What was typed in the box last time (a formula such as `depth / 2`): shown in place of
    /// the number when typing starts.
    pub remembered: Option<String>,
    /// Each name a formula may use, with what it is and its value.
    pub entries: Vec<Entry>,
    /// Set to what was typed when a sum typed in is taken.
    pub typed: &'a mut Option<String>,
}

impl<'a, N: Numeric> Number<'a, N> {
    pub fn new(value: &'a mut N) -> Self {
        let range = if N::INTEGRAL {
            N::MIN.to_f64()..=N::MAX.to_f64()
        } else {
            f64::NEG_INFINITY..=f64::INFINITY
        };
        Self {
            value,
            range,
            speed: None,
            prefix: String::new(),
            suffix: String::new(),
            max_decimals: None,
            fixed_decimals: None,
            step: None,
            parser: None,
            trim_zeros: false,
            name: String::new(),
            assist: None,
            explain: None,
        }
    }

    /// The lowest and highest the value may be; the arrows stop there.
    pub fn range<R: Numeric>(mut self, range: RangeInclusive<R>) -> Self {
        self.range = range.start().to_f64()..=range.end().to_f64();
        self
    }

    /// How much dragging sideways by one point changes the value.
    pub fn speed(mut self, speed: impl Into<f64>) -> Self {
        self.speed = Some(speed.into());
        self
    }

    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = prefix.into();
        self
    }

    /// What a screen reader calls the box: its label's words ("Cut Depth"), read with its
    /// unit ("Cut Depth, mm"). Without it the box would be heard as only its unit.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// The unit shown after the value; it also picks the arrows' step (see [`step_for`]).
    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = suffix.into();
        self
    }

    pub fn max_decimals(mut self, decimals: usize) -> Self {
        self.max_decimals = Some(decimals);
        self
    }

    pub fn fixed_decimals(mut self, decimals: usize) -> Self {
        self.fixed_decimals = Some(decimals);
        self
    }

    /// Shows only the places the value needs (`5 in`, not `5.000 in`), however finely it
    /// drags.
    pub fn trim_zeros(mut self) -> Self {
        self.trim_zeros = true;
        self
    }

    /// The arrows' step, in place of the one its unit gives.
    pub fn step(mut self, step: f64) -> Self {
        self.step = Some(step);
        self
    }

    /// Typing in the box shows what was typed there before and offers names as chips, and
    /// says what was typed once it is taken (see [`Assist`]).
    pub fn assist(mut self, assist: Assist<'a>) -> Self {
        self.assist = Some(assist);
        self
    }

    /// The box takes formulas, worked out by `explain` (the number in the box's units, or why
    /// there is none, said under the box): it gets the ƒ button and the builder, and
    /// right-click ▸ Insert variable….
    pub fn formula(mut self, explain: impl 'a + Fn(&str) -> Result<f64, String>) -> Self {
        let explain: Explain<'a> = std::rc::Rc::new(explain);
        let read = std::rc::Rc::clone(&explain);
        self.parser = Some(Box::new(move |text| read(text).ok()));
        self.explain = Some(explain);
        self
    }

    /// Reads what is typed (a sum, say) in place of a plain number.
    pub fn custom_parser(mut self, parser: impl 'a + Fn(&str) -> Option<f64>) -> Self {
        self.parser = Some(Box::new(parser));
        self
    }

    fn integer(&self) -> bool {
        N::INTEGRAL || self.fixed_decimals == Some(0) || self.max_decimals == Some(0)
    }

    /// One click's step: its own, else its unit's.
    pub fn nudge_step(&self) -> f64 {
        self.step
            .unwrap_or_else(|| step_for(&self.suffix, self.integer()))
    }
}

impl<N: Numeric> egui::Widget for Number<'_, N> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let step = self.nudge_step();
        let integer = self.integer();
        let Self {
            value,
            range,
            speed,
            prefix,
            suffix,
            max_decimals,
            fixed_decimals,
            parser,
            trim_zeros,
            name,
            assist,
            explain,
            ..
        } = self;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 1.0;
            // with help offered, a formula is typed in a box of its own (see `typed_box`)
            let key = ui.next_auto_id().with("number_typing");
            let mut assist = assist;
            let typing = if assist.is_some() {
                ui.data(|d| d.get_temp::<Typing>(key))
            } else {
                None
            };
            let mut response = if let (Some(help), Some(state)) = (assist.as_mut(), typing) {
                typed_box(
                    ui,
                    key,
                    state,
                    help,
                    (parser.as_ref(), explain.as_ref()),
                    (&mut *value, &range, integer),
                )
            } else {
                {
                    let box_ = Plain {
                        range: &range,
                        speed,
                        prefix,
                        suffix: &suffix,
                        max_decimals,
                        fixed_decimals,
                        trim_zeros,
                        name: &name,
                        step,
                        integer,
                    };
                    plain_box(
                        ui,
                        key,
                        &mut *value,
                        box_,
                        parser,
                        explain.as_ref(),
                        assist.as_ref(),
                    )
                }
            };
            if let Some(explain) = &explain {
                let held = assist.as_ref().and_then(|a| a.remembered.clone());
                let number = trimmed_value(value.to_f64(), max_decimals);
                let fx = ways_in(ui, key, &response, held, number);
                let entries = assist.as_ref().map_or(&[][..], |a| &a.entries[..]);
                let below = response.rect.union(fx.rect);
                if let Some(text) = formula::builder(ui, key, below, entries, explain, &suffix)
                    && let Ok(n) = explain(&text)
                {
                    let n = n.clamp(*range.start(), *range.end());
                    *value = N::from_f64(if integer { n.round() } else { n });
                    if let Some(help) = assist.as_mut() {
                        *help.typed = Some(text);
                    }
                    response.mark_changed();
                }
                response |= fx;
            }
            response
        })
        .inner
    }
}

/// Two ways into the builder of a box that takes formulas: the ƒ button beside it (`held`:
/// the formula it holds, if any) and right-click ▸ Insert variable…. The builder opens on what
/// is being typed, else the formula held, else the box's `number`. The ƒ button.
fn ways_in(
    ui: &mut egui::Ui,
    key: egui::Id,
    field: &egui::Response,
    held: Option<String>,
    number: String,
) -> egui::Response {
    let fx = formula::button(ui, key, held.as_deref());
    let mut insert = false;
    field.context_menu(|ui| {
        if ui
            .button(powerwhittle_i18n::tr!("number-box-insert-variable"))
            .clicked()
        {
            insert = true;
            ui.close();
        }
    });
    if fx.clicked() && formula::is_open(ui, key) {
        formula::close(ui, key);
    } else if fx.clicked() || insert {
        let typed = ui
            .data_mut(|d| d.remove_temp::<Typing>(key))
            .map(|t| t.text);
        formula::open(ui, key, typed.or(held).unwrap_or(number));
    }
    fx
}

/// How a box with no formula being typed in it looks and steps.
struct Plain<'s> {
    range: &'s RangeInclusive<f64>,
    speed: Option<f64>,
    prefix: String,
    suffix: &'s str,
    max_decimals: Option<usize>,
    fixed_decimals: Option<usize>,
    trim_zeros: bool,
    name: &'s str,
    step: f64,
    integer: bool,
}

/// The box with its arrows, as it is when no formula is being typed in it: clicked into, a
/// box with help starts typing (`start_typing`).
fn plain_box<N: Numeric>(
    ui: &mut egui::Ui,
    key: egui::Id,
    value: &mut N,
    b: Plain<'_>,
    parser: Option<Parser<'_>>,
    explain: Option<&Explain<'_>>,
    assist: Option<&Assist<'_>>,
) -> egui::Response {
    let Plain {
        range,
        speed,
        prefix,
        suffix,
        max_decimals,
        fixed_decimals,
        trim_zeros,
        name,
        step,
        integer,
    } = b;
    // no speed said: egui's own (1), and an empty prefix or suffix shows nothing
    // typed text is taken on Enter or on leaving the box, not key by key: a value
    // stored in other units comes back a hair off each frame, and egui would then
    // write it over the text half typed (`31.5` became `31.5.00`, #987); and `1/`,
    // on the way to `1/4`, would leave the value at 1 (#988)
    let mut drag = egui::DragValue::new(&mut *value)
        .update_while_editing(false)
        .range(range.clone())
        .speed(speed.unwrap_or(1.0))
        .prefix(prefix)
        .suffix(suffix.to_owned());
    if let Some(d) = max_decimals {
        drag = drag.max_decimals(d);
    }
    if let Some(d) = fixed_decimals {
        drag = drag.fixed_decimals(d);
    }
    // text that is no number leaves the value as it was, and says why under the box
    let (read, refused) = reader(parser);
    drag = drag.custom_parser(read);
    if trim_zeros && fixed_decimals.is_none() {
        drag = drag.custom_formatter(|n, places| {
            egui::emath::format_with_decimals_in_range(n, 0..=*places.end())
        });
    }
    let unit = suffix.trim();
    let field = ui.add(drag);
    let refused = refused.take().map(|text| refused_words(&text, explain));
    refusal(ui, key, &field, refused);
    if let Some(help) = assist
        && field.has_focus()
    {
        start_typing(ui, key, field.id, help, value.to_f64(), max_decimals);
    }
    if field.hovered() {
        crate::hint::hint(ui.ctx(), VALUE_HINT);
    }
    let now = value.to_f64();
    let (up, down) = arrows(
        ui,
        field.id,
        field.rect.height(),
        (now < *range.end(), now > *range.start()),
    );
    announce(name, unit, &field, [&up, &down]);
    let big = ui.input(|i| i.modifiers.shift);
    let by = if big { step * 10.0 } else { step };
    let words = |which: &str| {
        format!(
            "{which} by {}{}{unit}; hold Shift for {}{}{unit}",
            trimmed(step),
            if unit.is_empty() { "" } else { " " },
            trimmed(step * 10.0),
            if unit.is_empty() { "" } else { " " },
        )
    };
    if up.response.hovered() {
        crate::hint::hint(ui.ctx(), &words("Up"));
    }
    if down.response.hovered() {
        crate::hint::hint(ui.ctx(), &words("Down"));
    }
    let mut response = field | up.response | down.response;
    let times = up.times.cast_signed() - down.times.cast_signed();
    if times != 0 {
        let mut n = now;
        for _ in 0..times.unsigned_abs() {
            n = nudged(n, by, times > 0, range);
        }
        if integer {
            n = n.round();
        }
        if n.to_bits() != now.to_bits() {
            *value = N::from_f64(n);
            response.mark_changed();
        }
    }
    response
}

/// Why `text` was not taken: what the box's formula reader says (`explain`), else that it is
/// no number.
fn refused_words(text: &str, explain: Option<&Explain<'_>>) -> String {
    explain
        .and_then(|e| e(text).err())
        .unwrap_or_else(|| powerwhittle_i18n::tr!("number-box-refused", text = text.to_owned()))
}

/// What reads typed text in a box: `parser`, else [`read_number`]; and where the text it
/// could not read is put, for [`refusal`].
type Refused = std::rc::Rc<std::cell::RefCell<Option<String>>>;
fn reader(parser: Option<Parser<'_>>) -> (impl Fn(&str) -> Option<f64> + '_, Refused) {
    let refused = Refused::default();
    let told = std::rc::Rc::clone(&refused);
    let read = move |text: &str| {
        let n = match &parser {
            Some(parser) => parser(text),
            None => read_number(text),
        };
        if n.is_none() && !text.trim().is_empty() {
            *told.borrow_mut() = Some(text.trim().to_owned());
        }
        n
    };
    (read, refused)
}

/// How long the note under a box that refused what was typed stays up (s).
const REFUSED_FOR: f64 = 6.0;

/// Puts up the note under the box `key` saying why what was typed was not taken (`words`).
fn tell_refused(ui: &egui::Ui, key: egui::Id, words: String) {
    let now = ui.input(|i| i.time);
    ui.data_mut(|d| d.insert_temp(key.with("refused"), (now, words)));
}

/// Under `field`, for a few seconds, why what was just typed in it (if anything was:
/// `refused`) was not taken, the value kept.
fn refusal(ui: &egui::Ui, key: egui::Id, field: &egui::Response, refused: Option<String>) {
    let note = key.with("refused");
    let now = ui.input(|i| i.time);
    if let Some(words) = refused {
        tell_refused(ui, key, words);
    }
    let Some((at, words)) = ui.data(|d| d.get_temp::<(f64, String)>(note)) else {
        return;
    };
    // typed in again, or long enough: gone
    if now - at > REFUSED_FOR || field.has_focus() && now > at {
        ui.data_mut(|d| d.remove::<(f64, String)>(note));
        return;
    }
    egui::Area::new(note)
        .order(egui::Order::Tooltip)
        .fixed_pos(field.rect.left_bottom() + egui::vec2(0.0, 2.0))
        .show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_max_width(260.0);
                ui.colored_label(ui.visuals().error_fg_color, words);
            });
        });
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_secs_f64(REFUSED_FOR));
}

/// A box being typed in, with help ([`Assist`]): its text, whether it takes the keys next
/// frame (all of it picked, for typing over, or the cursor at its end), where its list was,
/// so a click on it is not taken for leaving the box, which entry of the list is picked, and
/// the word the list was closed on (Escape) so it stays closed until another is typed.
#[derive(Clone, Default)]
struct Typing {
    text: String,
    /// What it started from: left as it was, the value is not touched.
    from: String,
    focus: bool,
    select_all: bool,
    chips: Option<egui::Rect>,
    pick: usize,
    closed: Option<String>,
}

/// Clicked into, a box with help is typed in as text from now on, starting from the formula
/// it was last given (or its value), all of it picked to type over.
fn start_typing(
    ui: &egui::Ui,
    key: egui::Id,
    field: egui::Id,
    help: &Assist<'_>,
    value: f64,
    places: Option<usize>,
) {
    let text = help
        .remembered
        .clone()
        .unwrap_or_else(|| trimmed_value(value, places));
    let state = Typing {
        from: text.clone(),
        text,
        focus: true,
        select_all: true,
        ..Default::default()
    };
    ui.data_mut(|d| d.insert_temp(key, state));
    ui.memory_mut(|m| m.surrender_focus(field));
    ui.ctx().request_repaint();
}

/// The keys the list under the box takes while it is up: arrows move the pick, Enter or Tab
/// put the name picked in (which one, if so), Escape closes the list (whether it did).
fn list_keys(ui: &egui::Ui, state: &mut Typing, entries: &[Entry]) -> (Option<String>, bool) {
    let offer = offered(state, entries);
    let (mut put, mut closed) = (None, false);
    if offer.is_empty() {
        return (put, closed);
    }
    let count = offer.len();
    ui.input_mut(|i| {
        let none = egui::Modifiers::NONE;
        if i.consume_key(none, egui::Key::ArrowDown) {
            state.pick = (state.pick + 1) % count;
        }
        if i.consume_key(none, egui::Key::ArrowUp) {
            state.pick = (state.pick + count - 1) % count;
        }
        if i.consume_key(none, egui::Key::Enter) || i.consume_key(none, egui::Key::Tab) {
            put = offer.get(state.pick.min(count - 1)).map(|e| e.name.clone());
        }
        if i.consume_key(none, egui::Key::Escape) {
            state.closed = Some(last_word(&state.text).to_owned());
            closed = true;
        }
    });
    (put, closed)
}

/// `text`, typed in the box `key`, worked out into `value` (kept in `range`, whole when
/// `integer`), told as typed and `response` marked changed; when it is no number, the value is
/// kept and the note under the box says why.
fn take_typed<N: Numeric>(
    ui: &egui::Ui,
    key: egui::Id,
    text: &str,
    (typed, parse, explain): (
        &mut Option<String>,
        Option<&Parser<'_>>,
        Option<&Explain<'_>>,
    ),
    (value, range, integer): (&mut N, &RangeInclusive<f64>, bool),
    response: &mut egui::Response,
) {
    let parsed = match parse {
        Some(p) => p(text),
        None => text.parse().ok(),
    };
    match parsed {
        Some(n) => {
            let n = n.clamp(*range.start(), *range.end());
            let n = if integer { n.round() } else { n };
            *value = N::from_f64(n);
            *typed = Some(text.to_owned());
            response.mark_changed();
        }
        None if !text.is_empty() => tell_refused(ui, key, refused_words(text, explain)),
        None => {}
    }
}

/// What the list under the box offers for `state`'s text: the entries fitting the word being
/// typed, unless the list was closed on that word.
fn offered<'e>(state: &Typing, entries: &'e [Entry]) -> Vec<&'e Entry> {
    let word = last_word(&state.text);
    if state.closed.as_deref() == Some(word) {
        return Vec::new();
    }
    formula::fitting(entries, word, formula::after_number(&state.text, word))
}

/// The box while a formula is typed in it: the variable list under it for the word being
/// typed (arrows pick, Enter or Tab put the name in, Escape closes it), and on Enter or
/// leaving it the formula worked out into `value` (kept in `range`, whole when `integer`)
/// and told as typed. Escape leaves the value as it was; a formula that is no number does
/// too, and says why under the box.
fn typed_box<N: Numeric>(
    ui: &mut egui::Ui,
    key: egui::Id,
    mut state: Typing,
    help: &mut Assist<'_>,
    (parse, explain): (Option<&Parser<'_>>, Option<&Explain<'_>>),
    (value, range, integer): (&mut N, &RangeInclusive<f64>, bool),
) -> egui::Response {
    let edit_id = key.with("edit");
    let width = ui.spacing().interact_size.x * 2.0;
    // the list takes the keys it uses before the box sees them
    let listed = !offered(&state, &help.entries).is_empty();
    let (put, closed_now) = list_keys(ui, &mut state, &help.entries);
    let works = explain.is_none_or(|e| state.text.trim().is_empty() || e(&state.text).is_ok());
    let mut edit = egui::TextEdit::singleline(&mut state.text)
        .id(edit_id)
        .desired_width(width)
        // with the list up, Tab puts a name in instead of moving on
        .lock_focus(listed);
    if !works {
        edit = edit.text_color(ui.visuals().error_fg_color);
    }
    let mut response = ui.add(edit);
    // typing is no change yet: only a formula taken is (see below)
    response.flags.remove(egui::response::Flags::CHANGED);
    if response.changed() || state.text != state.from {
        // a new word typed: the list may open again
        if state.closed.as_deref() != Some(last_word(&state.text)) {
            state.closed = None;
        }
    }
    // the arrows' room kept, so nothing beside the box moves
    let height = response.rect.height();
    ui.allocate_exact_size(
        egui::vec2((height * 0.75).max(10.0), height),
        egui::Sense::hover(),
    );
    if std::mem::take(&mut state.focus) {
        response.request_focus();
        if let Some(mut edit) = egui::TextEdit::load_state(ui.ctx(), edit_id) {
            let end = egui::text::CCursor::new(state.text.chars().count());
            let from = if state.select_all {
                egui::text::CCursor::new(0)
            } else {
                end
            };
            edit.cursor
                .set_char_range(Some(egui::text::CCursorRange::two(from, end)));
            edit.store(ui.ctx(), edit_id);
        }
    }
    let was_on_chips = state.chips.take();
    let offer = offered(&state, &help.entries);
    if offer.len() <= state.pick {
        state.pick = 0;
    }
    let clicked =
        formula::typing_list(ui, key, response.rect, &offer, state.pick, &mut state.chips);
    if closed_now {
        // Escape closed the list only: typing goes on where it was
        state.focus = true;
        state.select_all = false;
        ui.data_mut(|d| d.insert_temp(key, state));
        return response;
    }
    if let Some(name) = put.or(clicked) {
        state.text = with_last_word(&state.text, &name);
        state.focus = true;
        state.select_all = false;
        state.pick = 0;
        ui.data_mut(|d| d.insert_temp(key, state));
        ui.ctx().request_repaint();
        return response;
    }
    if response.lost_focus() {
        let (escaped, entered, pointer) = ui.input(|i| {
            (
                i.key_pressed(egui::Key::Escape),
                i.key_pressed(egui::Key::Enter),
                i.pointer.interact_pos(),
            )
        });
        // a click on the list takes the keys from the box for a moment: typing goes on
        let on_chips = was_on_chips
            .zip(pointer)
            .is_some_and(|(r, p)| r.contains(p));
        if on_chips && !escaped && !entered {
            state.focus = true;
            state.select_all = false;
            ui.data_mut(|d| d.insert_temp(key, state));
            return response;
        }
        ui.data_mut(|d| d.remove::<Typing>(key));
        // clicked in and out: no change, not even the places shown rounded off
        if state.text != state.from && !escaped {
            let help = (&mut *help.typed, parse, explain);
            take_typed(
                ui,
                key,
                state.text.trim(),
                help,
                (value, range, integer),
                &mut response,
            );
        }
        return response;
    }
    ui.data_mut(|d| d.insert_temp(key, state));
    response
}

/// The name being typed at the end of `text`: its last run of letters, digits and _, when it
/// starts with a letter (a number's digits are no name).
fn last_word(text: &str) -> &str {
    let start = text
        .char_indices()
        .rev()
        .take_while(|(_, c)| c.is_ascii_alphanumeric() || *c == '_')
        .last()
        .map_or(text.len(), |(i, _)| i);
    let word = &text[start..];
    if word.starts_with(|c: char| c.is_ascii_alphabetic()) {
        word
    } else {
        ""
    }
}

/// `text` with the name being typed at its end made `name` (or `name` added).
fn with_last_word(text: &str, name: &str) -> String {
    let word = last_word(text);
    format!("{}{name}", &text[..text.len() - word.len()])
}

/// A value as typing starts on it: the places it has, up to `places` (six when not said).
fn trimmed_value(value: f64, places: Option<usize>) -> String {
    let s = format!("{value:.*}", places.unwrap_or(6));
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        s
    }
}

/// Names the box and its arrows for a screen reader: "Cut Depth, mm", "Increase Cut Depth".
/// A box given no name keeps egui's (its unit).
fn announce(name: &str, unit: &str, field: &egui::Response, [up, down]: [&Pressed; 2]) {
    if name.is_empty() {
        return;
    }
    let heard = if unit.is_empty() {
        name.to_owned()
    } else {
        // both already in the language shown: only joined, as the box shows them side by side
        format!("{name}, {unit}")
    };
    field.clone().accessible_name(heard);
    for (arrow, key) in [(up, "number-box-increase"), (down, "number-box-decrease")] {
        let words = powerwhittle_i18n::tr!(key, name = name);
        arrow
            .response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, arrow.on, &words));
    }
}

/// A step as the status bar writes it: 0.1, 5, 1000.
fn trimmed(n: f64) -> String {
    let s = format!("{n:.4}");
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// A button's response and how many steps it asked for this frame.
struct Pressed {
    response: egui::Response,
    times: u32,
    /// Whether it can be pressed (not at its limit, not greyed out).
    on: bool,
}

/// The up and down buttons, stacked as high as the value beside them; each may be off (at
/// its limit).
fn arrows(
    ui: &mut egui::Ui,
    id: egui::Id,
    height: f32,
    (can_up, can_down): (bool, bool),
) -> (Pressed, Pressed) {
    let width = (height * 0.75).max(10.0);
    let (whole, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let half = egui::vec2(width, height / 2.0);
    let top = egui::Rect::from_min_size(whole.min, half);
    let bottom = egui::Rect::from_min_size(whole.min + egui::vec2(0.0, height / 2.0), half);
    let up = arrow(ui, top, id.with("number_up"), true, can_up);
    let down = arrow(ui, bottom, id.with("number_down"), false, can_down);
    (up, down)
}

/// When a button was first pressed and when it last stepped, while it is held.
#[derive(Clone, Copy)]
struct Held {
    since: f64,
    last: f64,
}

fn arrow(ui: &mut egui::Ui, rect: egui::Rect, id: egui::Id, up: bool, on: bool) -> Pressed {
    // clicked, but never a Tab stop: the box beside it takes the arrow keys
    let sense = if on && ui.is_enabled() {
        egui::Sense::CLICK
    } else {
        egui::Sense::hover()
    };
    let response = ui.interact(rect, id, sense);
    let mut times = 0;
    let now = ui.input(|i| i.time);
    if on && response.is_pointer_button_down_on() {
        let held = ui.data(|d| d.get_temp::<Held>(id));
        match held {
            None => {
                times = 1;
                ui.data_mut(|d| {
                    d.insert_temp(
                        id,
                        Held {
                            since: now,
                            last: now,
                        },
                    )
                });
            }
            Some(h) if now - h.since > REPEAT_AFTER && now - h.last >= REPEAT_EVERY => {
                times = 1;
                ui.data_mut(|d| d.insert_temp(id, Held { last: now, ..h }));
            }
            Some(_) => {}
        }
        ui.ctx().request_repaint();
    } else {
        ui.data_mut(|d| d.remove::<Held>(id));
        // a screen reader's press: one step (a mouse press stepped already, while held)
        if on && ui.input(|i| i.has_accesskit_action_request(id, egui::accesskit::Action::Click)) {
            times = 1;
        }
    }
    if ui.is_rect_visible(rect) {
        let visuals = if on && ui.is_enabled() {
            *ui.style().interact(&response)
        } else {
            ui.style().visuals.widgets.noninteractive
        };
        let painter = ui.painter();
        let corner = if up {
            egui::CornerRadius {
                ne: 2,
                ..Default::default()
            }
        } else {
            egui::CornerRadius {
                se: 2,
                ..Default::default()
            }
        };
        painter.rect(
            rect.shrink(0.5),
            corner,
            visuals.weak_bg_fill,
            visuals.bg_stroke,
            egui::StrokeKind::Inside,
        );
        let c = rect.center();
        let w = (rect.width() * 0.25).min(rect.height() * 0.4);
        let h = w * 0.8;
        let points = if up {
            vec![
                egui::pos2(c.x - w, c.y + h / 2.0),
                egui::pos2(c.x + w, c.y + h / 2.0),
                egui::pos2(c.x, c.y - h / 2.0),
            ]
        } else {
            vec![
                egui::pos2(c.x - w, c.y - h / 2.0),
                egui::pos2(c.x, c.y + h / 2.0),
                egui::pos2(c.x + w, c.y - h / 2.0),
            ]
        };
        let colour = if on && ui.is_enabled() {
            visuals.fg_stroke.color
        } else {
            ui.style().visuals.weak_text_color()
        };
        painter.add(egui::Shape::convex_polygon(
            points,
            colour,
            egui::Stroke::NONE,
        ));
    }
    Pressed {
        response,
        times,
        on: on && ui.is_enabled(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_unit_steps_by_an_amount_that_means_something_in_it() {
        assert_eq!(step_for(" mm", false), 0.1);
        assert_eq!(step_for(" in", false), 0.01);
        assert_eq!(step_for(" %", false), 1.0);
        assert_eq!(step_for("°", false), 1.0);
        assert_eq!(step_for(" mm/min", false), 100.0);
        assert_eq!(step_for("inches/min", false), 5.0);
        assert_eq!(step_for(" in/min", false), 5.0);
        assert_eq!(step_for(" r.p.m.", false), 1000.0);
        assert_eq!(step_for(" rpm", false), 1000.0);
        assert_eq!(step_for("", true), 1.0);
        assert_eq!(step_for("", false), 0.1);
    }

    #[test]
    fn whole_numbers_never_step_by_less_than_one() {
        assert_eq!(step_for(" mm", true), 1.0);
        assert_eq!(step_for(" in", true), 1.0);
        assert_eq!(step_for(" rpm", true), 1000.0);
    }

    #[test]
    fn a_nudge_leaves_no_float_dust() {
        let any = f64::NEG_INFINITY..=f64::INFINITY;
        assert_eq!(nudged(6.3, 0.1, true, &any), 6.4);
        assert_eq!(nudged(0.7, 0.1, true, &any), 0.8);
        assert_eq!(nudged(6.35, 0.1, true, &any), 6.4);
        assert_eq!(nudged(0.25, 0.01, false, &any), 0.24);
        assert_eq!(nudged(0.3, 0.1, false, &any), 0.2);
    }

    #[test]
    fn a_value_between_steps_goes_to_the_next_step_not_a_step_further() {
        // the 5 mm clearance shown in an inch job is 0.19685 in: clicking up to a quarter
        // inch must give 0.25 in exactly, not 0.24685 in (G-code Z0.2469)
        let any = f64::NEG_INFINITY..=f64::INFINITY;
        let five_mm = 5.0 / 25.4;
        let mut n = five_mm;
        for _ in 0..6 {
            n = nudged(n, 0.01, true, &any);
        }
        assert_eq!(n, 0.25);
        assert_eq!(nudged(five_mm, 0.01, true, &any), 0.2);
        assert_eq!(nudged(five_mm, 0.01, false, &any), 0.19);
        // on a step already, a click is one whole step
        assert_eq!(nudged(0.2, 0.01, true, &any), 0.21);
        assert_eq!(nudged(0.2, 0.01, false, &any), 0.19);
        assert_eq!(nudged(-0.125, 0.1, true, &any), -0.1);
    }

    #[test]
    fn a_nudge_stops_at_the_fields_limits() {
        assert_eq!(nudged(99.5, 1.0, true, &(0.0..=100.0)), 100.0);
        assert_eq!(nudged(0.05, 0.1, false, &(0.0..=100.0)), 0.0);
        assert_eq!(nudged(1.0, 1.0, false, &(1.0..=12.0)), 1.0);
    }

    #[test]
    fn its_own_step_wins_over_its_units() {
        let mut v = 1.0;
        assert_eq!(
            Number::new(&mut v).suffix(" mm").step(0.5).nudge_step(),
            0.5
        );
        let mut v = 1.0;
        assert_eq!(
            Number::new(&mut v)
                .suffix(" mm")
                .fixed_decimals(0)
                .nudge_step(),
            1.0
        );
        let mut flutes = 2_u32;
        assert_eq!(Number::new(&mut flutes).nudge_step(), 1.0);
    }

    /// Runs one frame of a number box over `value`, the pointer at `pointer`, pressed or not;
    /// the box's rectangle.
    fn frame(
        ctx: &egui::Context,
        value: &mut f64,
        range: RangeInclusive<f64>,
        pointer: Option<(egui::Pos2, bool)>,
        time: f64,
    ) -> egui::Rect {
        let mut input = egui::RawInput {
            time: Some(time),
            ..Default::default()
        };
        if let Some((at, pressed)) = pointer {
            input.events.push(egui::Event::PointerMoved(at));
            input.events.push(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        let mut rect = egui::Rect::NOTHING;
        // no renderer takes a headless frame's texture changes
        ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                rect = ui
                    .add(Number::new(value).range(range.clone()).suffix(" mm"))
                    .rect;
            });
        })
        .textures_delta
        .clear();
        rect
    }

    fn up_spot(rect: egui::Rect) -> egui::Pos2 {
        egui::pos2(rect.right() - 3.0, rect.top() + 3.0)
    }

    fn down_spot(rect: egui::Rect) -> egui::Pos2 {
        egui::pos2(rect.right() - 3.0, rect.bottom() - 3.0)
    }

    #[test]
    fn clicking_the_arrows_nudges_the_value_by_one_step() {
        let ctx = egui::Context::default();
        let mut value = 6.4;
        let rect = frame(&ctx, &mut value, 0.0..=100.0, None, 0.0);
        frame(
            &ctx,
            &mut value,
            0.0..=100.0,
            Some((up_spot(rect), true)),
            0.1,
        );
        frame(
            &ctx,
            &mut value,
            0.0..=100.0,
            Some((up_spot(rect), false)),
            0.15,
        );
        assert_eq!(value, 6.5);
        frame(
            &ctx,
            &mut value,
            0.0..=100.0,
            Some((down_spot(rect), true)),
            0.2,
        );
        frame(
            &ctx,
            &mut value,
            0.0..=100.0,
            Some((down_spot(rect), false)),
            0.25,
        );
        assert_eq!(value, 6.4);
    }

    #[test]
    fn holding_an_arrow_keeps_nudging() {
        let ctx = egui::Context::default();
        let mut value = 1.0;
        let rect = frame(&ctx, &mut value, 0.0..=100.0, None, 0.0);
        frame(
            &ctx,
            &mut value,
            0.0..=100.0,
            Some((up_spot(rect), true)),
            0.1,
        );
        // held, the pointer still: no events, only time passing
        for i in 1..=10 {
            frame(
                &ctx,
                &mut value,
                0.0..=100.0,
                None,
                0.1 + f64::from(i) * 0.1,
            );
        }
        assert!(
            value >= 1.4,
            "held for a second it should have gone on: {value}"
        );
    }

    #[test]
    fn the_arrow_does_nothing_at_the_limit() {
        let ctx = egui::Context::default();
        let mut value = 100.0;
        let rect = frame(&ctx, &mut value, 0.0..=100.0, None, 0.0);
        frame(
            &ctx,
            &mut value,
            0.0..=100.0,
            Some((up_spot(rect), true)),
            0.1,
        );
        frame(
            &ctx,
            &mut value,
            0.0..=100.0,
            Some((up_spot(rect), false)),
            0.15,
        );
        assert_eq!(value, 100.0);
    }

    /// The accessibility tree of one frame showing `add` in a panel.
    fn tree(add: impl FnOnce(&mut egui::Ui)) -> egui::accesskit::TreeUpdate {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut add = Some(add);
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                if let Some(add) = add.take() {
                    add(ui);
                }
            });
        });
        out.textures_delta.clear();
        out.platform_output.accesskit_update.expect("a tree")
    }

    fn named(tree: &egui::accesskit::TreeUpdate, role: egui::accesskit::Role) -> Vec<String> {
        tree.nodes
            .iter()
            .filter(|(_, n)| n.role() == role)
            .map(|(_, n)| n.label().unwrap_or_default().to_owned())
            .collect()
    }

    #[test]
    fn a_screen_reader_hears_a_number_box_by_its_name_and_unit() {
        let mut depth = 6.0;
        let tree = tree(|ui| {
            ui.add(Number::new(&mut depth).suffix(" mm").name("Cut Depth"));
        });
        assert_eq!(
            named(&tree, egui::accesskit::Role::SpinButton),
            ["Cut Depth, mm"]
        );
    }

    #[test]
    fn a_number_box_with_no_unit_is_heard_by_its_name_alone() {
        let mut flutes = 2_u32;
        let tree = tree(|ui| {
            ui.add(Number::new(&mut flutes).name("Flutes"));
        });
        assert_eq!(named(&tree, egui::accesskit::Role::SpinButton), ["Flutes"]);
    }

    #[test]
    fn the_arrows_are_named_buttons_left_out_of_the_tab_order() {
        let mut depth = 6.0;
        let tree = tree(|ui| {
            ui.add(Number::new(&mut depth).suffix(" mm").name("Cut Depth"));
        });
        let mut buttons = named(&tree, egui::accesskit::Role::Button);
        buttons.sort();
        assert_eq!(buttons, ["Decrease Cut Depth", "Increase Cut Depth"]);
        let focusable = tree
            .nodes
            .iter()
            .filter(|(_, n)| n.role() == egui::accesskit::Role::Button)
            .filter(|(_, n)| n.supports_action(egui::accesskit::Action::Focus))
            .count();
        // the box itself takes the arrow keys; Tab goes straight on to the next setting
        assert_eq!(focusable, 0);
    }

    #[test]
    fn a_screen_readers_click_on_an_arrow_steps_the_value_once() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut depth = 6.0;
        let run = |events: Vec<egui::Event>, depth: &mut f64| {
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.add(Number::new(depth).suffix(" mm").name("Cut Depth"));
                });
            });
            out.textures_delta.clear();
            out.platform_output.accesskit_update.expect("a tree")
        };
        let tree = run(vec![], &mut depth);
        let arrow = |label: &str| {
            tree.nodes
                .iter()
                .find(|(_, n)| n.label() == Some(label))
                .map(|(id, _)| *id)
                .expect("the arrow")
        };
        let click = |target| {
            egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: target,
                data: None,
            })
        };
        let (up, down) = (arrow("Increase Cut Depth"), arrow("Decrease Cut Depth"));
        run(vec![click(up)], &mut depth);
        assert_eq!(depth, 6.1);
        run(vec![], &mut depth);
        assert_eq!(depth, 6.1, "one click, one step");
        run(vec![click(down)], &mut depth);
        run(vec![click(down)], &mut depth);
        assert_eq!(depth, 5.9);
    }

    /// Every number box is named for a screen reader: `.name(` follows each `Number::new(`
    /// before the end of its statement.
    #[test]
    fn every_number_box_has_a_name() {
        let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut nameless = Vec::new();
        let mut stack = vec![crates];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).expect("crates folder").flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if path.file_name().is_some_and(|n| n != "target") {
                        stack.push(path);
                    }
                } else if path.extension().is_some_and(|e| e == "rs")
                    && !path.ends_with("bug-report/src/number.rs")
                {
                    let text = std::fs::read_to_string(&path).unwrap_or_default();
                    for (at, _) in text.match_indices("Number::new(") {
                        let line = text[..at].lines().count();
                        if !names_itself(&text[at..]) {
                            nameless.push(format!("{}:{line}", path.display()));
                        }
                    }
                }
            }
        }
        assert!(
            nameless.is_empty(),
            "give each number box .name(\"…\") (its label's words), so a screen reader says \
             what it is and not only its unit:\n{}",
            nameless.join("\n")
        );
    }

    /// Whether the builder chain starting `code` calls `.name(` before it closes: before the
    /// bracket that holds it closes, or the statement ends.
    fn names_itself(code: &str) -> bool {
        let mut depth = 0_i32;
        let mut i = 0;
        let bytes = code.as_bytes();
        while i < bytes.len() {
            if bytes[i..].starts_with(b".name(") {
                return true;
            }
            match bytes[i] {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => {
                    depth -= 1;
                    if depth < 0 {
                        return false;
                    }
                }
                b';' | b',' if depth == 0 => return false,
                _ => {}
            }
            i += 1;
        }
        false
    }

    /// Every number box is this one, so they all have the arrows: none is a bare `DragValue`.
    #[test]
    fn no_form_uses_a_number_box_without_arrows() {
        let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut bare = Vec::new();
        let mut stack = vec![crates];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).expect("crates folder").flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if path.file_name().is_some_and(|n| n != "target") {
                        stack.push(path);
                    }
                } else if path.extension().is_some_and(|e| e == "rs")
                    && !path.ends_with("bug-report/src/number.rs")
                {
                    let text = std::fs::read_to_string(&path).unwrap_or_default();
                    for (i, line) in text.lines().enumerate() {
                        if line.contains("DragValue::new(")
                            || line.contains("DragValue::from_get_set(")
                        {
                            bare.push(format!("{}:{}", path.display(), i + 1));
                        }
                    }
                }
            }
        }
        assert!(
            bare.is_empty(),
            "use powerwhittle_bug_report::number::Number, so the box has its up and down \
             buttons:\n{}",
            bare.join("\n")
        );
    }
}

#[cfg(test)]
mod assist_tests;

#[cfg(test)]
mod typing_tests;

#[cfg(test)]
mod formula_tests;
