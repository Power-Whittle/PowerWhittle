//! Draw Text's text box as a small word processor: the word processor's buttons over it
//! (Bold, Italic, Underline, Strike-through, bullets, indents, size, alignment across and
//! up and down, line spacing), and the words in it shown as they will be drawn. A button
//! changes the picked words, or all of them when none are picked; Ctrl+B, Ctrl+I and Ctrl+U
//! do the same while the box is being typed in (and only then: elsewhere Ctrl+I imports).
//!
//! The styles live beside the plain text (`styles`, `lines`, `upright`), kept in step with
//! it by [`rich::after_edit`] as the words are typed.

use super::format_bar::{self, Icon};
use super::{Units, Value, egui};
use cmd_draw_text::rich::{self, LineLook, Run, Switch, Upright};

/// Whether `params` are a form's whose text box is rich (Draw Text's): it keeps how
/// underlines are drawn beside the text.
pub fn is_rich(key: &str, params: &Value) -> bool {
    key == "text" && params.get("lines_as").is_some()
}

/// The text box and its buttons, editing `params` (Draw Text's). Whether anything changed.
pub fn edit(ui: &mut egui::Ui, params: &mut Value, units: Units) -> bool {
    let id = ui.make_persistent_id("rich_text_box");
    let text = params["text"].as_str().unwrap_or_default().to_owned();
    let count = text.chars().count();
    let mut runs: Vec<Run> = serde_json::from_value(params["styles"].clone()).unwrap_or_default();
    let mut lines: Vec<LineLook> =
        serde_json::from_value(params["lines"].clone()).unwrap_or_default();
    let picked = egui::text_edit::TextEditState::load(ui.ctx(), id)
        .and_then(|s| s.cursor.char_range())
        .map_or((count, count), |r| {
            let [a, b] = r.sorted_cursors();
            (a.index.0.min(count), b.index.0.min(count))
        });
    let some = picked.0 < picked.1;
    let mut changed = false;
    ui.vertical(|ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            changed |= switches(ui, params, &mut runs, count, picked, id);
            format_bar::gap(ui);
            changed |= line_buttons(ui, &text, &mut lines, picked);
            format_bar::gap(ui);
            changed |= size_box(ui, params, &mut runs, count, picked, (some, units));
            format_bar::gap(ui);
            changed |= align_buttons(ui, params);
            format_bar::gap(ui);
            changed |= line_spacing(ui, params);
        });
        let mut edited = text.clone();
        let height = params["height"].as_f64().unwrap_or(10.0);
        let shown_runs = runs.clone();
        let mut layouter = |ui: &egui::Ui, buf: &dyn egui::TextBuffer, wrap: f32| {
            let job = styled(ui, buf.as_str(), &shown_runs, height, wrap);
            ui.fonts_mut(|f| f.layout_job(job))
        };
        let response = ui.add(
            egui::TextEdit::multiline(&mut edited)
                .id(id)
                .desired_rows(3)
                .layouter(&mut layouter),
        );
        if edited != text {
            runs = rich::after_edit(&runs, &text, &edited);
            lines = lines_after_edit(&lines, &text, &edited);
            params["text"] = Value::String(edited);
            changed = true;
        }
        // the word processor's keys, only while the box is being typed in
        if response.has_focus() {
            let count = params["text"].as_str().unwrap_or_default().chars().count();
            for (key, switch) in [
                (egui::Key::B, Switch::Bold),
                (egui::Key::I, Switch::Italic),
                (egui::Key::U, Switch::Underline),
            ] {
                if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, key)) {
                    toggle(params, &mut runs, count, picked, switch);
                    changed = true;
                }
            }
        }
    });
    if changed {
        params["styles"] = serde_json::to_value(&runs).expect("styles serialise");
        params["lines"] = serde_json::to_value(&lines).expect("lines serialise");
    }
    changed
}

/// Bold, Italic, Underline and Strike-through: lit while the picked words (or, with none
/// picked, the whole text) have it.
fn switches(
    ui: &mut egui::Ui,
    params: &mut Value,
    runs: &mut Vec<Run>,
    count: usize,
    picked: (usize, usize),
    _box: egui::Id,
) -> bool {
    let mut changed = false;
    for (icon, switch) in [
        (Icon::Bold, Switch::Bold),
        (Icon::Italic, Switch::Italic),
        (Icon::Underline, Switch::Underline),
        (Icon::Strike, Switch::Strike),
    ] {
        let on = lit(params, runs, count, picked, switch);
        if format_bar::button(ui, icon, on).clicked() {
            toggle(params, runs, count, picked, switch);
            changed = true;
        }
    }
    changed
}

/// Whether `switch` shows lit: the whole text's own bold or italic, or every picked
/// character (every character, with none picked) having it.
fn lit(params: &Value, runs: &[Run], count: usize, picked: (usize, usize), switch: Switch) -> bool {
    let whole = match switch {
        Switch::Bold => params["bold"].as_bool().unwrap_or_default(),
        Switch::Italic => params["italic"].as_bool().unwrap_or_default(),
        Switch::Underline | Switch::Strike => false,
    };
    let span = if picked.0 < picked.1 {
        picked
    } else {
        (0, count)
    };
    whole || rich::all_on(runs, count, span, switch)
}

/// `switch` changed for the picked words; with none picked, for the whole text: its own
/// bold or italic, or every character's underline or strike-through.
fn toggle(
    params: &mut Value,
    runs: &mut Vec<Run>,
    count: usize,
    picked: (usize, usize),
    switch: Switch,
) {
    if picked.0 < picked.1 {
        *runs = rich::toggled(runs, count, picked, switch);
        return;
    }
    match switch {
        Switch::Bold | Switch::Italic => {
            let key = if switch == Switch::Bold {
                "bold"
            } else {
                "italic"
            };
            let on = params[key].as_bool().unwrap_or_default();
            params[key] = Value::Bool(!on);
        }
        Switch::Underline | Switch::Strike => {
            *runs = rich::toggled(runs, count, (0, count), switch);
        }
    }
}

/// Bullets and the two indent buttons, for the lines the picked words are on (or the line
/// the cursor is on).
fn line_buttons(
    ui: &mut egui::Ui,
    text: &str,
    lines: &mut Vec<LineLook>,
    picked: (usize, usize),
) -> bool {
    let (first, last) = lines_of(text, picked);
    if lines.len() <= last {
        lines.resize(last + 1, LineLook::default());
    }
    let mut changed = false;
    let bulleted = (first..=last).all(|i| lines[i].bullet);
    if format_bar::button(ui, Icon::Bullets, bulleted).clicked() {
        for l in &mut lines[first..=last] {
            l.bullet = !bulleted;
        }
        changed = true;
    }
    let indented = (first..=last).any(|i| lines[i].indent > 0);
    if format_bar::button(ui, Icon::IndentLess, false).clicked() && indented {
        for l in &mut lines[first..=last] {
            l.indent = l.indent.saturating_sub(1);
        }
        changed = true;
    }
    if format_bar::button(ui, Icon::IndentMore, false).clicked() {
        for l in &mut lines[first..=last] {
            l.indent = l.indent.saturating_add(1).min(8);
        }
        changed = true;
    }
    // nothing kept for plain lines at the end
    while lines.last() == Some(&LineLook::default()) {
        lines.pop();
    }
    changed
}

/// The first and last line the characters from `start` to `end` are on.
fn lines_of(text: &str, (start, end): (usize, usize)) -> (usize, usize) {
    let line_at = |at: usize| text.chars().take(at).filter(|&c| c == '\n').count();
    (line_at(start), line_at(end))
}

/// The lines' bullets and indents moved with an edit from `old` to `new`: a new line
/// takes the look of the line it was split from, a joined line's look goes.
fn lines_after_edit(lines: &[LineLook], old: &str, new: &str) -> Vec<LineLook> {
    let (o, n): (Vec<char>, Vec<char>) = (old.chars().collect(), new.chars().collect());
    let same_start = o.iter().zip(&n).take_while(|(a, b)| a == b).count();
    let room = o.len().min(n.len()) - same_start;
    let same_end = o
        .iter()
        .rev()
        .zip(n.iter().rev())
        .take(room)
        .take_while(|(a, b)| a == b)
        .count();
    let breaks = |s: &[char]| s.iter().filter(|&&c| c == '\n').count();
    let removed = breaks(&o[same_start..o.len() - same_end]);
    let added = breaks(&n[same_start..n.len() - same_end]);
    let at = breaks(&o[..same_start]);
    let mut out = lines.to_vec();
    if out.len() <= at + removed {
        out.resize(at + removed + 1, LineLook::default());
    }
    let carried = out[at];
    out.drain(at + 1..=at + removed);
    for _ in 0..added {
        out.insert(at + 1, carried);
    }
    while out.last() == Some(&LineLook::default()) {
        out.pop();
    }
    out
}

/// The size box: the picked words' capital height (with none picked, the text's own).
fn size_box(
    ui: &mut egui::Ui,
    params: &mut Value,
    runs: &mut Vec<Run>,
    count: usize,
    picked: (usize, usize),
    (some, units): (bool, Units),
) -> bool {
    let height = params["height"].as_f64().unwrap_or(10.0);
    let mm = if some {
        rich::looks(runs, count)[picked.0].size.unwrap_or(height)
    } else {
        height
    };
    // shown in the job's units, kept in mm
    let (per, suffix, speed) = match units {
        Units::Inch => (25.4, " in", 0.005),
        Units::Mm => (1.0, " mm", 0.1),
    };
    let mut size = mm / per;
    let response = ui
        .add(
            powerwhittle_bug_report::number::Number::new(&mut size)
                .name(powerwhittle_i18n::tr!("format-size"))
                .speed(speed)
                .range(0.004..=1000.0)
                .suffix(suffix),
        )
        .on_hover_text(powerwhittle_i18n::tr!("format-size"));
    if !response.changed() {
        return false;
    }
    let size = size * per;
    if some {
        let own = (size - height).abs() > 1e-9;
        *runs = rich::sized(runs, count, picked, own.then_some(size));
    } else {
        params["height"] = Value::from(size);
    }
    true
}

/// Left, centre and right, then top, middle and bottom.
fn align_buttons(ui: &mut egui::Ui, params: &mut Value) -> bool {
    let mut changed = false;
    let now = params["align"].as_str().unwrap_or("left").to_owned();
    for (value, icon) in [
        ("left", Icon::AlignLeft),
        ("center", Icon::AlignCenter),
        ("right", Icon::AlignRight),
    ] {
        if format_bar::button(ui, icon, now == value).clicked() && now != value {
            params["align"] = Value::String(value.to_owned());
            changed = true;
        }
    }
    format_bar::gap(ui);
    let upright: Option<Upright> = serde_json::from_value(params["upright"].clone()).ok();
    for (value, icon) in [
        (Upright::Top, Icon::Top),
        (Upright::Middle, Icon::Middle),
        (Upright::Bottom, Icon::Bottom),
    ] {
        if format_bar::button(ui, icon, upright == Some(value)).clicked() {
            // pressed again: back to how the mode always sets it
            params["upright"] = if upright == Some(value) {
                Value::Null
            } else {
                serde_json::to_value(value).expect("serialises")
            };
            changed = true;
        }
    }
    changed
}

/// The line spacing box, with its icon.
fn line_spacing(ui: &mut egui::Ui, params: &mut Value) -> bool {
    let edge = ui.spacing().interact_size.y;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(edge, edge), egui::Sense::hover());
    format_bar::draw_icon(ui, Icon::LineSpacing, rect, ui.visuals().text_color());
    let mut value = params["line_spacing"].as_f64().unwrap_or(100.0);
    let response = ui
        .add(
            powerwhittle_bug_report::number::Number::new(&mut value)
                .name(Icon::LineSpacing.hint())
                .speed(1.0)
                .range(50.0..=300.0)
                .suffix(" %"),
        )
        .on_hover_text(Icon::LineSpacing.hint());
    if response.changed() {
        params["line_spacing"] = Value::from(value);
    }
    response.changed()
}

/// The words as the box shows them: each part in its look, bigger or smaller by its size
/// against the text's own (within reason, so the box stays readable).
fn styled(
    ui: &egui::Ui,
    text: &str,
    runs: &[Run],
    height: f64,
    wrap: f32,
) -> egui::text::LayoutJob {
    let body = egui::TextStyle::Body.resolve(ui.style());
    let ink = ui.visuals().text_color();
    let strong = ui.visuals().strong_text_color();
    let each = rich::looks(runs, text.chars().count());
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = wrap;
    let mut chars = text.char_indices().peekable();
    let mut i = 0;
    while let Some((start, _)) = chars.next() {
        let look = each.get(i).copied().unwrap_or_default();
        let mut end = text.len();
        let mut j = i + 1;
        while let Some(&(at, _)) = chars.peek() {
            if each.get(j).copied().unwrap_or_default() != look {
                end = at;
                break;
            }
            chars.next();
            j += 1;
        }
        #[expect(clippy::cast_possible_truncation, reason = "a screen size")]
        let scale = (look.size.unwrap_or(height) / height).clamp(0.6, 1.8) as f32;
        let line = egui::Stroke::new(1.0, if look.bold { strong } else { ink });
        let format = egui::TextFormat {
            font_id: egui::FontId::new(body.size * scale, body.family.clone()),
            color: if look.bold { strong } else { ink },
            italics: look.italic,
            underline: if look.underline {
                line
            } else {
                egui::Stroke::NONE
            },
            strikethrough: if look.strike {
                line
            } else {
                egui::Stroke::NONE
            },
            ..Default::default()
        };
        job.append(&text[start..end], 0.0, format);
        i = j;
    }
    job
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_line_keeps_the_bullet_of_the_line_it_was_split_from() {
        let bullet = LineLook {
            bullet: true,
            indent: 1,
        };
        let split = lines_after_edit(&[bullet], "ab", "a\nb");
        assert_eq!(split, vec![bullet, bullet]);
        let joined = lines_after_edit(&split, "a\nb", "ab");
        assert_eq!(joined, vec![bullet]);
        // a plain line under a bulleted one stays plain when typed in
        let typed = lines_after_edit(&[bullet], "a\nb", "a\nbc");
        assert_eq!(typed, vec![bullet]);
    }

    #[test]
    fn the_lines_the_picked_words_are_on() {
        assert_eq!(lines_of("ab\ncd\nef", (1, 4)), (0, 1));
        assert_eq!(lines_of("ab\ncd\nef", (7, 7)), (2, 2));
    }

    #[test]
    fn only_draw_texts_text_box_is_rich() {
        let draw_text = serde_json::to_value(cmd_draw_text::Params::default()).unwrap();
        assert!(is_rich("text", &draw_text));
        assert!(!is_rich("font", &draw_text));
        assert!(!is_rich("text", &serde_json::json!({ "text": "a" })));
    }
}
