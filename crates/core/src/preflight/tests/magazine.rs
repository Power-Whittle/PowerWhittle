//! Bits not in the tool changer: a must fix unless auto numbering is on.

use super::*;
use crate::bit_numbers::BitNumbers;

#[test]
fn a_bit_not_in_the_magazine_must_be_fixed_unless_auto_numbering_is_on() {
    let cut = slot("Slot", 50.0, 20.0, 180.0, 3.0);
    let slots = vec![Some("3 mm Ball Nose".into()), None];
    let limits = |auto: bool| Limits {
        name: "Shop ATC".into(),
        slots: slots.clone(),
        numbers: BitNumbers::new([&cut], &slots, auto),
        ..Limits::default()
    };
    let off = check(&job(), &[&cut], &limits(false));
    let changer: Vec<&Finding> = off
        .iter()
        .filter(|f| f.check == Check::ToolChanger)
        .collect();
    assert_eq!(changer.len(), 1, "one finding, not a warning too: {off:?}");
    assert_eq!(changer[0].severity, Severity::Error);
    let said = &changer[0].message;
    for part in [
        "Slot",
        "6 mm End Mill",
        "magazine of Shop ATC",
        "Load it in a slot",
    ] {
        assert!(said.contains(part), "{part} in {said}");
    }
    // ticked: numbered past the last slot, and only the warning that it is changed by hand
    let on = check(&job(), &[&cut], &limits(true));
    let changer: Vec<&Finding> = on
        .iter()
        .filter(|f| f.check == Check::ToolChanger)
        .collect();
    assert_eq!(changer.len(), 1, "{on:?}");
    assert_eq!(changer[0].severity, Severity::Warning);
    assert!(
        changer[0].message.contains("saved as T3"),
        "{}",
        changer[0].message
    );
}

#[test]
fn a_bit_not_in_the_magazine_is_refused_whichever_way_the_bits_are_changed() {
    let cut = slot("Slot", 50.0, 20.0, 180.0, 3.0);
    // a file for each bit: the tool changer's slots are not checked, its numbers still are
    let limits = Limits {
        numbers: BitNumbers::new([&cut], &[Some("3 mm Ball Nose".into())], false),
        ..Limits::default()
    };
    let found = check(&job(), &[&cut], &limits);
    assert!(
        found
            .iter()
            .any(|f| f.check == Check::ToolChanger && f.severity == Severity::Error),
        "{found:?}"
    );
}
