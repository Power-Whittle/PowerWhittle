//! Typing into a plain number box (no help): decimals and fractions kept, even where the
//! value is stored in other units than it is shown in (issues #987 and #988).

use super::*;

/// One frame of a box showing `mm` in inches, as the Bit Library and Machine Configuration
/// do: the value worked out again from millimetres every frame. The box's rectangle and the
/// texts drawn.
fn frame(
    ctx: &egui::Context,
    mm: &mut f64,
    events: Vec<egui::Event>,
    time: f64,
) -> (egui::Rect, Vec<String>) {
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
    let mut out = ctx.run_ui(input, |ui| {
        let mut shown = *mm / 25.4;
        let r = ui.add(
            Number::new(&mut shown)
                .range(0.0..=f64::MAX)
                .max_decimals(4)
                .suffix(" in")
                .name("Width"),
        );
        if r.changed() {
            *mm = shown * 25.4;
        }
        field = r.rect;
    });
    out.textures_delta.clear();
    let texts = out
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
            _ => None,
        })
        .collect();
    (field, texts)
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

fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

/// Clicks into the box over `mm`, types `text` one key a frame, presses Enter: the value
/// in millimetres after.
fn type_in(mm: f64, text: &str) -> f64 {
    type_and_see(mm, text).0
}

/// As [`type_in`], with the texts drawn the frame after.
fn type_and_see(mm: f64, text: &str) -> (f64, Vec<String>) {
    let ctx = egui::Context::default();
    let mut mm = mm;
    let mut time = 0.0;
    let (rect, _) = frame(&ctx, &mut mm, vec![], time);
    // the value, left of the arrows
    let at = egui::pos2(rect.left() + 8.0, rect.center().y);
    time += 0.1;
    frame(&ctx, &mut mm, click(at), time);
    for c in text.chars() {
        time += 0.1;
        frame(&ctx, &mut mm, vec![egui::Event::Text(c.to_string())], time);
    }
    time += 0.1;
    frame(&ctx, &mut mm, vec![key(egui::Key::Enter)], time);
    time += 0.1;
    let (_, texts) = frame(&ctx, &mut mm, vec![], time);
    (mm, texts)
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn a_decimal_typed_in_a_box_shown_in_inches_is_kept() {
    // 31.5 in typed over 30 in: not 31 in (#987)
    let mm = type_in(30.0 * 25.4, "31.5");
    assert!(close(mm, 31.5 * 25.4), "{} in", mm / 25.4);
    let mm = type_in(6.35, "0.125");
    assert!(close(mm, 0.125 * 25.4), "{} in", mm / 25.4);
    // whatever the box held before
    for from in [800.0, 812.8, 1000.0, 3.0, 6.35, 12.7] {
        for typed in ["31.5", "0.25", "0.125", "0.8", "12.375"] {
            let want: f64 = typed.parse().unwrap();
            let mm = type_in(from, typed);
            assert!(
                close(mm, want * 25.4),
                "{typed} typed over {from} mm gave {} in",
                mm / 25.4
            );
        }
    }
}

#[test]
fn a_fraction_typed_in_a_box_is_its_value() {
    // 1/4 is a quarter inch, not 1 in (#988)
    let mm = type_in(3.175, "1/4");
    assert!(close(mm, 6.35), "{} in", mm / 25.4);
    let mm = type_in(3.175, "1 1/2");
    assert!(close(mm, 1.5 * 25.4), "{} in", mm / 25.4);
}

#[test]
fn text_that_is_no_number_leaves_the_value_as_it_was() {
    let mm = type_in(6.35, "1/");
    assert!(close(mm, 6.35), "{} in", mm / 25.4);
}

#[test]
fn text_that_is_no_number_says_so_under_the_box() {
    let (_, texts) = type_and_see(6.35, "1/");
    assert!(
        texts.iter().any(|t| t.contains("“1/” is not a number")),
        "{texts:?}"
    );
    let (_, texts) = type_and_see(6.35, "0.5");
    assert!(
        !texts.iter().any(|t| t.contains("is not a number")),
        "{texts:?}"
    );
}

#[test]
fn plain_numbers_fractions_and_mixed_numbers_read() {
    assert_eq!(read_number("31.5"), Some(31.5));
    assert_eq!(read_number(" −2 "), Some(-2.0));
    assert_eq!(read_number("1/4"), Some(0.25));
    assert_eq!(read_number("3 / 8"), Some(0.375));
    assert_eq!(read_number("1 1/4"), Some(1.25));
    assert_eq!(read_number("-1 1/4"), Some(-1.25));
    assert_eq!(read_number("1/0"), None);
    assert_eq!(read_number("1/"), None);
    assert_eq!(read_number("abc"), None);
    assert_eq!(read_number("1,000"), None);
}
