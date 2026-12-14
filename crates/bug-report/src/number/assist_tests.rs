//! A number box with help: what was typed in it before, names offered as chips.

use super::*;

/// What one frame drew and said: the box's rectangle, where each text was drawn, and
/// whether the box changed.
struct Drawn {
    field: egui::Rect,
    texts: Vec<(String, egui::Rect)>,
    changed: bool,
}

/// One frame of a box over `value`, remembering `remembered` and offering depth (16) and
/// dowel (6); `typed` is told what was typed.
fn frame(
    ctx: &egui::Context,
    value: &mut f64,
    remembered: Option<&str>,
    typed: &mut Option<String>,
    events: Vec<egui::Event>,
    time: f64,
) -> Drawn {
    let input = egui::RawInput {
        time: Some(time),
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(800.0, 600.0),
        )),
        events,
        ..Default::default()
    };
    let mut field = egui::Rect::NOTHING;
    let mut changed = false;
    let mut out = ctx.run_ui(input, |ui| {
        let parse = |t: &str| match t.trim() {
            "depth / 2" => Some(8.0),
            "depth" => Some(16.0),
            t => t.parse().ok(),
        };
        let r = ui.add(
            Number::new(&mut *value)
                .suffix(" mm")
                .name("Depth")
                .custom_parser(parse)
                .assist(Assist {
                    remembered: remembered.map(str::to_owned),
                    entries: ["depth", "dowel"]
                        .iter()
                        .zip(["16", "6"])
                        .map(|(name, value)| Entry {
                            name: (*name).into(),
                            what: "Document variable".into(),
                            value: value.into(),
                            ..Default::default()
                        })
                        .collect(),
                    typed: &mut *typed,
                }),
        );
        field = r.rect;
        changed = r.changed();
    });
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
    Drawn {
        field,
        texts,
        changed,
    }
}

fn click(at: egui::Pos2) -> Vec<egui::Event> {
    let button = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    vec![egui::Event::PointerMoved(at), button(true), button(false)]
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

/// Steps frames until nothing more happens, with `events` in the first.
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

    fn step(&mut self, events: Vec<egui::Event>) -> Drawn {
        let mut events = Some(events);
        let mut last = None;
        for _ in 0..3 {
            self.time += 0.1;
            let d = frame(
                &self.ctx,
                &mut self.value,
                self.remembered,
                &mut self.typed,
                events.take().unwrap_or_default(),
                self.time,
            );
            self.changed |= d.changed;
            last = Some(d);
        }
        last.expect("three frames")
    }

    fn text_at(d: &Drawn, starts: &str) -> Option<egui::Pos2> {
        d.texts
            .iter()
            .find(|(t, _)| t.starts_with(starts))
            .map(|(_, r)| r.center())
    }
}

#[test]
fn typing_in_a_box_offers_the_names_that_fit_and_a_chip_click_puts_one_in() {
    let mut b = Box::new(3.0, None);
    let d = b.step(vec![]);
    let d = b.step(click(d.field.center()));
    assert!(
        Box::text_at(&d, "depth").is_none(),
        "no chips before a name is typed, so the field below stays clear"
    );
    let d = b.step(vec![egui::Event::Text("dep".into())]);
    let chip = Box::text_at(&d, "depth").expect("depth fits what is typed");
    assert!(Box::text_at(&d, "dowel").is_none(), "dowel does not");
    assert!(
        d.texts.iter().any(|(t, _)| t.contains("16")),
        "a chip shows its value"
    );
    b.step(click(chip));
    let d = b.step(vec![egui::Event::Text(" / 2".into())]);
    assert!(
        d.texts.iter().any(|(t, _)| t == "depth / 2"),
        "the chip's name went in and typing went on: {:?}",
        d.texts
    );
    b.step(key(egui::Key::Enter));
    assert_eq!(b.value, 8.0);
    assert!(b.changed);
    assert_eq!(
        b.typed.as_deref(),
        Some("depth / 2"),
        "what was typed is told"
    );
}

#[test]
fn a_box_starts_from_the_sum_typed_in_it_before() {
    let mut b = Box::new(8.0, Some("depth / 2"));
    let d = b.step(vec![]);
    let d = b.step(click(d.field.center()));
    assert!(
        d.texts.iter().any(|(t, _)| t == "depth / 2"),
        "{:?}",
        d.texts
    );
    // typed over with a plain number: that is what is told
    b.step(vec![egui::Event::Text("5".into())]);
    b.step(key(egui::Key::Enter));
    assert_eq!(b.value, 5.0);
    assert_eq!(b.typed.as_deref(), Some("5"));
}

#[test]
fn escape_leaves_the_value_as_it_was() {
    let mut b = Box::new(3.0, None);
    let d = b.step(vec![]);
    b.step(click(d.field.center()));
    b.step(vec![egui::Event::Text("depth".into())]);
    b.step(key(egui::Key::Escape));
    assert_eq!(b.value, 3.0);
    assert_eq!(b.typed, None);
    assert!(!b.changed);
}

#[test]
fn the_name_being_typed_is_the_last_word() {
    assert_eq!(last_word("depth / do"), "do");
    assert_eq!(last_word("3 + 12"), "");
    assert_eq!(last_word(""), "");
    assert_eq!(with_last_word("depth / do", "dowel"), "depth / dowel");
    assert_eq!(with_last_word("2 * ", "depth"), "2 * depth");
}

#[test]
fn clicked_in_and_out_the_value_is_untouched() {
    // 5 mm shown in inches: rewritten from its text it would be 4.99999 mm
    let five_mm = 5.0 / 25.4;
    let mut b = Box::new(five_mm, None);
    let d = b.step(vec![]);
    b.step(click(d.field.center()));
    b.step(key(egui::Key::Tab));
    assert_eq!(b.value.to_bits(), five_mm.to_bits());
    assert!(!b.changed);
    assert_eq!(b.typed, None);
}
