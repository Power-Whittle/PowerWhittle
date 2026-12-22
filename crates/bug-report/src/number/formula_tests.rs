//! A number box's variable list, three ways in: typing a letter, the ƒ button, and
//! right-click ▸ Insert variable….

use super::*;

/// One frame's texts, where each was drawn, and the box.
struct Drawn {
    field: egui::Rect,
    texts: Vec<(String, egui::Rect)>,
}

fn entries() -> Vec<Entry> {
    let entry = |name: &str, what: &str, value: &str, also: &[&str]| Entry {
        name: name.into(),
        what: what.into(),
        value: value.into(),
        also: also.iter().map(|a| (*a).to_owned()).collect(),
        unit: false,
    };
    vec![
        entry("W", "Material width", "600 mm", &["width", "x"]),
        entry("depth", "Document variable", "16", &[]),
        entry("dowel", "Document variable", "6", &[]),
        Entry {
            unit: true,
            ..entry("in", "inches, or \"", "25.4 mm", &[])
        },
        Entry {
            unit: true,
            ..entry("mm", "millimetres", "1 mm", &[])
        },
        Entry {
            unit: true,
            ..entry("m", "metres", "1000 mm", &[])
        },
    ]
}

fn explain(t: &str) -> Result<f64, String> {
    match t.trim() {
        "depth / 2" => Ok(8.0),
        "depth" => Ok(16.0),
        "dowel" => Ok(6.0),
        "W" => Ok(600.0),
        "2 m" => Ok(2000.0),
        "2 in" => Ok(50.8),
        "W + depth" => Ok(616.0),
        "whelm" => Err("No variable called whelm".into()),
        t => t.parse().map_err(|_| format!("{t} is no number")),
    }
}

struct Box {
    ctx: egui::Context,
    value: f64,
    remembered: Option<&'static str>,
    typed: Option<String>,
    time: f64,
    changed: bool,
}

impl Box {
    fn new(value: f64, remembered: Option<&'static str>) -> Self {
        let mut b = Self {
            ctx: egui::Context::default(),
            value,
            remembered,
            typed: None,
            time: 0.0,
            changed: false,
        };
        b.step(vec![]);
        b
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> Drawn {
        self.time += 0.1;
        let input = egui::RawInput {
            time: Some(self.time),
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 600.0),
            )),
            events,
            ..Default::default()
        };
        let mut field = egui::Rect::NOTHING;
        let mut changed = false;
        let (value, remembered, typed) = (&mut self.value, self.remembered, &mut self.typed);
        let mut out = self.ctx.run_ui(input, |ui| {
            let r = ui.add(
                Number::new(&mut *value)
                    .suffix(" mm")
                    .name("Depth")
                    .formula(explain)
                    .assist(Assist {
                        remembered: remembered.map(str::to_owned),
                        entries: entries(),
                        typed: &mut *typed,
                    }),
            );
            field = r.rect;
            changed = r.changed();
        });
        self.changed |= changed;
        out.textures_delta.clear();
        let texts = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some((
                    t.galley.text().to_owned(),
                    t.galley.rect.translate(t.pos.to_vec2()),
                )),
                _ => None,
            })
            .collect();
        Drawn { field, texts }
    }

    fn step(&mut self, events: Vec<egui::Event>) -> Drawn {
        let mut events = Some(events);
        let mut last = None;
        for _ in 0..3 {
            last = Some(self.frame(events.take().unwrap_or_default()));
        }
        last.expect("three frames")
    }

    fn typing(&mut self) {
        let d = self.step(vec![]);
        self.step(click(d.field.center()));
    }
}

fn has(d: &Drawn, starts: &str) -> bool {
    d.texts.iter().any(|(t, _)| t.starts_with(starts))
}

fn at(d: &Drawn, starts: &str) -> egui::Pos2 {
    d.texts
        .iter()
        .find(|(t, _)| t.starts_with(starts))
        .map_or_else(
            || panic!("no {starts:?} in {:?}", d.texts),
            |(_, r)| r.center(),
        )
}

fn press(button: egui::PointerButton, at: egui::Pos2) -> Vec<egui::Event> {
    let event = |pressed| egui::Event::PointerButton {
        pos: at,
        button,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    vec![egui::Event::PointerMoved(at), event(true), event(false)]
}

fn click(at: egui::Pos2) -> Vec<egui::Event> {
    press(egui::PointerButton::Primary, at)
}

fn key(key: egui::Key) -> Vec<egui::Event> {
    vec![egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }]
}

fn text(t: &str) -> Vec<egui::Event> {
    vec![egui::Event::Text(t.into())]
}

#[test]
fn a_letter_opens_the_list_under_the_box_and_a_digit_never_does() {
    let mut b = Box::new(3.0, None);
    b.typing();
    let d = b.step(text("2"));
    assert!(!has(&d, "W · "), "a digit opens nothing: {:?}", d.texts);
    let d = b.step(text(" + w"));
    assert!(
        has(&d, "W · Material width · 600 mm"),
        "found by its word, with what it is and its value: {:?}",
        d.texts
    );
    assert!(!has(&d, "depth · "), "only what fits");
}

#[test]
fn arrows_pick_and_enter_puts_the_name_in() {
    let mut b = Box::new(3.0, None);
    b.typing();
    let d = b.step(text("d"));
    assert!(has(&d, "depth · ") && has(&d, "dowel · "), "{:?}", d.texts);
    b.step(key(egui::Key::ArrowDown));
    b.step(key(egui::Key::Enter));
    assert!(!b.changed, "Enter put the name in; it did not take the box");
    b.step(key(egui::Key::Enter));
    assert_eq!(b.value, 6.0, "dowel, the second, went in");
    assert_eq!(b.typed.as_deref(), Some("dowel"));
}

#[test]
fn tab_puts_the_first_in() {
    let mut b = Box::new(3.0, None);
    b.typing();
    b.step(text("de"));
    b.step(key(egui::Key::Tab));
    b.step(text(" / 2"));
    b.step(key(egui::Key::Enter));
    assert_eq!(b.value, 8.0);
}

#[test]
fn escape_closes_the_list_and_typing_goes_on() {
    let mut b = Box::new(3.0, None);
    b.typing();
    b.step(text("dep"));
    let d = b.step(key(egui::Key::Escape));
    assert!(!has(&d, "depth · "), "closed: {:?}", d.texts);
    b.step(text("th"));
    b.step(key(egui::Key::Enter));
    assert_eq!(b.value, 16.0, "the box was still being typed in");
}

#[test]
fn units_are_offered_after_a_number_and_a_whole_one_is_taken_as_typed() {
    let mut b = Box::new(3.0, None);
    b.typing();
    let d = b.step(text("2 i"));
    assert!(has(&d, "in · "), "{:?}", d.texts);
    b.step(key(egui::Key::Enter));
    b.step(key(egui::Key::Enter));
    assert_eq!(b.value, 50.8);
    let mut b = Box::new(3.0, None);
    b.typing();
    let d = b.step(text("2 m"));
    assert!(
        !has(&d, "mm · "),
        "m is a whole unit already: {:?}",
        d.texts
    );
    b.step(key(egui::Key::Enter));
    assert_eq!(b.value, 2000.0, "Enter took the box as typed");
    let mut b = Box::new(3.0, None);
    b.typing();
    let d = b.step(text("i"));
    assert!(!has(&d, "in · "), "no unit at the start of a word");
}

#[test]
fn a_formula_that_fails_keeps_the_last_value_and_says_why() {
    let mut b = Box::new(3.0, None);
    b.typing();
    b.step(text("whelm"));
    let d = b.step(key(egui::Key::Enter));
    assert_eq!(b.value, 3.0);
    assert!(!b.changed);
    assert!(
        has(&d, "No variable called whelm"),
        "the reason is shown under the box: {:?}",
        d.texts
    );
}

#[test]
fn the_formula_button_opens_the_whole_list_with_a_live_result() {
    let mut b = Box::new(3.0, Some("depth / 2"));
    let d = b.step(vec![]);
    let d = b.step(click(at(&d, "ƒ")));
    assert!(
        has(&d, "depth / 2"),
        "starts from the formula: {:?}",
        d.texts
    );
    assert!(has(&d, "= 8 mm"), "the live result: {:?}", d.texts);
    for every in ["W", "depth", "dowel", "in", "mm", "m"] {
        assert!(
            d.texts.iter().any(|(t, _)| t == every),
            "{every} is listed: {:?}",
            d.texts
        );
    }
    for sign in ["+", "−", "×", "÷", "(", ")"] {
        assert!(d.texts.iter().any(|(t, _)| t == sign), "{sign} button");
    }
}

#[test]
fn in_the_builder_a_double_click_inserts_and_use_takes_the_box() {
    let mut b = Box::new(3.0, None);
    let d = b.step(vec![]);
    b.step(click(at(&d, "ƒ")));
    // the formula line starts from the value, all of it picked to type over
    let d = b.step(text("W"));
    let d = b.step(click(at(&d, "+")));
    let row = d
        .texts
        .iter()
        .find(|(t, _)| t == "depth")
        .map(|(_, r)| r.center())
        .expect("depth's row");
    let mut double = click(row);
    double.extend(click(row));
    let d = b.step(double);
    assert!(has(&d, "W + depth"), "{:?}", d.texts);
    assert!(has(&d, "= 616 mm"), "{:?}", d.texts);
    b.step(click(at(&d, "Use")));
    assert_eq!(b.value, 616.0);
    assert!(b.changed);
    assert_eq!(b.typed.as_deref(), Some("W + depth"));
}

#[test]
fn the_builder_says_why_a_formula_fails_and_cannot_be_used() {
    let mut b = Box::new(3.0, None);
    let d = b.step(vec![]);
    b.step(click(at(&d, "ƒ")));
    let d = b.step(text("whelm"));
    assert!(has(&d, "No variable called whelm"), "{:?}", d.texts);
    b.step(click(at(&d, "Use")));
    assert_eq!(b.value, 3.0);
    let d = b.step(key(egui::Key::Escape));
    assert!(!has(&d, "No variable called"), "Escape closed it");
    assert_eq!(b.value, 3.0);
}

#[test]
fn right_click_offers_insert_variable() {
    let mut b = Box::new(3.0, None);
    let d = b.step(vec![]);
    let d = b.step(press(egui::PointerButton::Secondary, d.field.center()));
    let d = b.step(click(at(&d, "Insert variable")));
    assert!(
        has(&d, "Material width"),
        "the builder opened: {:?}",
        d.texts
    );
}

#[test]
fn what_fits_a_word_is_found_by_name_or_its_other_words() {
    let all = entries();
    let names = |word: &str, after_number: bool| -> Vec<String> {
        formula::fitting(&all, word, after_number)
            .iter()
            .map(|e| e.name.clone())
            .collect()
    };
    assert_eq!(names("wid", false), ["W"]);
    assert_eq!(names("d", false), ["depth", "dowel"]);
    assert!(
        names("depth", false).is_empty(),
        "typed whole: nothing to offer"
    );
    assert!(names("i", false).is_empty(), "a unit only after a number");
    assert_eq!(names("i", true), ["in"]);
    assert!(names("m", true).is_empty(), "m is a whole unit");
}
