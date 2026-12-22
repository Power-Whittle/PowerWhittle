//! The number each bit is written with (the post's `[T]`), worked out once for the whole job
//! so every file of a save, and every save of the job, gives a bit the same number and no two
//! bits the same one. A controller skips a bit change to the number already loaded (FluidNC
//! does nothing for an `M6` to the current tool), so two bits sharing a number would leave
//! the first in the spindle.
//!
//! On a machine with a tool changer a bit loaded in a slot is that slot's number. A bit not
//! loaded gets its own number past the last slot when the machine allows it (Machine
//! Configuration's "Allow auto tool numbering for bits not in the magazine"), else it has
//! none and is refused where it would be made or saved. A laser and a drill bank are never in
//! a slot ([`Toolpath::bit_from_a_slot`]), so they get a number past the last one either way.
//! Without a tool changer a bit is its own Bit Number, else the lowest number no other bit of
//! the job has.

use crate::document::Document;
use crate::toolpath::Toolpath;

/// Each bit of a job with the number it is written with, in the order the toolpaths are
/// listed; `None` for a bit not in the tool changer while auto numbering is off.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BitNumbers {
    bits: Vec<(String, Option<u32>)>,
}

impl BitNumbers {
    /// The numbers of the bits `toolpaths` use, taken in order, on a machine whose tool
    /// changer has `slots` (the bit loaded in each, slot 1 first; empty for no tool
    /// changer), giving bits not loaded numbers of their own past the last slot when
    /// `auto_numbers`.
    pub fn new<'a>(
        toolpaths: impl IntoIterator<Item = &'a Toolpath>,
        slots: &[Option<String>],
        auto_numbers: bool,
    ) -> Self {
        let mut used: Vec<(&str, u32)> = vec![];
        let mut from_a_slot = std::collections::BTreeSet::new();
        for toolpath in toolpaths {
            let tool = &toolpath.tool;
            if !used.iter().any(|(name, _)| *name == tool.name) {
                used.push((&tool.name, tool.number));
            }
            if toolpath.bit_from_a_slot() {
                from_a_slot.insert(tool.name.as_str());
            }
        }
        let bits = if slots.is_empty() {
            own_numbers(&used)
        } else {
            by_slot(&used, slots, |bit| {
                auto_numbers || !from_a_slot.contains(bit)
            })
        };
        let numbers = Self { bits };
        debug_assert!(
            numbers.each_number_once(),
            "two bits share a number: {numbers:?}"
        );
        numbers
    }

    /// The numbers of every bit `doc`'s toolpaths use, in the order they are listed: the
    /// same for every file and every save of the job, whichever toolpaths it writes.
    pub fn of_job(doc: &Document, slots: &[Option<String>], auto_numbers: bool) -> Self {
        Self::new(doc.toolpaths.values(), slots, auto_numbers)
    }

    /// The number `bit` is written with: `None` when it is not one of these bits, or is not
    /// in the tool changer while auto numbering is off.
    pub fn of(&self, bit: &str) -> Option<u32> {
        self.bits
            .iter()
            .find(|(name, _)| name == bit)
            .and_then(|&(_, number)| number)
    }

    /// The number `bit` is written with, or why it has none, in words that say what to do.
    pub fn number(&self, bit: &str) -> Result<u32, String> {
        match self.bits.iter().find(|(name, _)| name == bit) {
            Some(&(_, Some(number))) => Ok(number),
            Some((_, None)) => Err(not_in_magazine(bit, "the machine")),
            None => Err(format!(
                "{bit} was not numbered with the job's other bits. Save the toolpaths again"
            )),
        }
    }

    /// Each bit, in the order first listed, with its number (`None`: not in the tool
    /// changer while auto numbering is off).
    pub fn iter(&self) -> impl Iterator<Item = (&str, Option<u32>)> {
        self.bits
            .iter()
            .map(|(name, number)| (name.as_str(), *number))
    }

    /// The bits that have no number: not in the tool changer while auto numbering is off.
    pub fn not_numbered(&self) -> Vec<&str> {
        self.iter()
            .filter(|(_, number)| number.is_none())
            .map(|(name, _)| name)
            .collect()
    }

    /// Whether no two bits share a number.
    fn each_number_once(&self) -> bool {
        let mut seen = std::collections::BTreeSet::new();
        self.bits
            .iter()
            .filter_map(|(_, n)| *n)
            .all(|n| seen.insert(n))
    }
}

/// Without a tool changer: each bit its own Bit Number, unless a bit listed before it already
/// has that number; else the lowest number no bit of the job has as its own or was given.
fn own_numbers(used: &[(&str, u32)]) -> Vec<(String, Option<u32>)> {
    let mut taken: std::collections::BTreeSet<u32> = used
        .iter()
        .map(|&(_, own)| own)
        .filter(|&own| own != 0)
        .collect();
    let mut given = std::collections::BTreeSet::new();
    used.iter()
        .map(|&(name, own)| {
            let number = if own != 0 && given.insert(own) {
                own
            } else {
                let free = (1..=u32::MAX)
                    .find(|n| !taken.contains(n))
                    .unwrap_or(u32::MAX);
                taken.insert(free);
                given.insert(free);
                free
            };
            (name.to_owned(), Some(number))
        })
        .collect()
}

/// With a tool changer: each bit its slot, else (where it `may_be_past` them) the next number
/// past the last slot, in the order the bits are listed; else none.
fn by_slot(
    used: &[(&str, u32)],
    slots: &[Option<String>],
    may_be_past: impl Fn(&str) -> bool,
) -> Vec<(String, Option<u32>)> {
    let mut next = u32::try_from(slots.len()).unwrap_or(u32::MAX);
    used.iter()
        .map(|&(name, _)| {
            let slot = slots
                .iter()
                .position(|s| s.as_deref() == Some(name))
                .and_then(|i| u32::try_from(i + 1).ok());
            let number = slot.or_else(|| {
                may_be_past(name).then(|| {
                    next = next.saturating_add(1);
                    next
                })
            });
            (name.to_owned(), number)
        })
        .collect()
}

/// What is said of `bit` not loaded in `machine`'s tool changer while auto numbering is off:
/// nothing is saved with it, and how to put that right.
pub fn not_in_magazine(bit: &str, machine: &str) -> String {
    format!(
        "{bit} is not in the magazine of {machine}'s tool changer, and auto tool numbering is \
         off, so nothing is saved with it. Load it in a slot in Machine Configuration, or tick \
         \"Allow auto tool numbering for bits not in the magazine\" there to give it a number \
         of its own and change it by hand"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolpath::Tool;

    fn cut(bit: &str, own: u32) -> Toolpath {
        Toolpath {
            name: format!("Cut with {bit}"),
            strategy: "profile_toolpath".into(),
            params: serde_json::Value::Null,
            tool: Tool {
                name: bit.into(),
                number: own,
                ..Tool::default()
            },
            vectors: vec![],
            moves: vec![],
            visible: true,
            power: vec![],
            stale: false,
            group: None,
            drill_bank: None,
            fallbacks: vec![],
            across: vec![],
            feeds: vec![],
            knife: vec![],
        }
    }

    fn numbers(n: &BitNumbers) -> Vec<(&str, Option<u32>)> {
        n.iter().collect()
    }

    fn slots(loaded: &[Option<&str>]) -> Vec<Option<String>> {
        loaded.iter().map(|s| s.map(str::to_owned)).collect()
    }

    #[test]
    fn a_bit_in_the_magazine_is_always_its_slot_number() {
        let job = [cut("6 mm", 9), cut("V-Bit", 1), cut("6 mm", 9)];
        let magazine = slots(&[None, Some("V-Bit"), Some("6 mm")]);
        for auto in [false, true] {
            let n = BitNumbers::new(&job, &magazine, auto);
            assert_eq!(numbers(&n), [("6 mm", Some(3)), ("V-Bit", Some(2))]);
        }
    }

    #[test]
    fn with_auto_numbering_bits_off_the_magazine_get_numbers_past_its_last_slot() {
        let job = [
            cut("Ball", 2),
            cut("V-Bit", 0),
            cut("Drill", 0),
            cut("Ball", 2),
            cut("Flat", 0),
        ];
        let magazine = slots(&[Some("V-Bit"), None, None]);
        let n = BitNumbers::new(&job, &magazine, true);
        assert_eq!(
            numbers(&n),
            [
                ("Ball", Some(4)),
                ("V-Bit", Some(1)),
                ("Drill", Some(5)),
                ("Flat", Some(6)),
            ],
            "unique, in the order first listed, never a slot's number"
        );
    }

    #[test]
    fn without_auto_numbering_a_bit_off_the_magazine_has_no_number() {
        let job = [cut("V-Bit", 0), cut("Ball", 0), cut("Drill", 0)];
        let magazine = slots(&[Some("V-Bit")]);
        let n = BitNumbers::new(&job, &magazine, false);
        assert_eq!(n.of("V-Bit"), Some(1));
        assert_eq!(n.not_numbered(), ["Ball", "Drill"]);
        let why = n.number("Ball").unwrap_err();
        assert!(why.contains("Ball") && why.contains("magazine"), "{why}");
        assert!(
            why.contains("Load it in a slot") && why.contains("Allow auto tool numbering"),
            "says what to do: {why}"
        );
    }

    #[test]
    fn without_a_tool_changer_own_numbers_are_kept_and_the_rest_never_meet_them() {
        // the unnumbered V-Bit comes first, but 1 and 2 are other bits' own numbers
        let job = [
            cut("V-Bit", 0),
            cut("6 mm", 1),
            cut("Ball", 2),
            cut("Drill", 0),
        ];
        let n = BitNumbers::new(&job, &[], false);
        assert_eq!(
            numbers(&n),
            [
                ("V-Bit", Some(3)),
                ("6 mm", Some(1)),
                ("Ball", Some(2)),
                ("Drill", Some(4)),
            ]
        );
    }

    #[test]
    fn without_a_tool_changer_two_bits_sharing_an_own_number_are_told_apart() {
        let job = [cut("6 mm", 1), cut("3 mm", 1), cut("V-Bit", 0)];
        let n = BitNumbers::new(&job, &[], false);
        assert_eq!(
            numbers(&n),
            [("6 mm", Some(1)), ("3 mm", Some(2)), ("V-Bit", Some(3))]
        );
    }

    #[test]
    fn no_two_bits_ever_share_a_number() {
        let names = ["A", "B", "C", "D", "E", "F"];
        for own in 0..=4u32 {
            for size in 0..=4usize {
                for auto in [false, true] {
                    let job: Vec<Toolpath> = names
                        .iter()
                        .enumerate()
                        .map(|(i, name)| cut(name, (u32::try_from(i).unwrap() * own) % 3))
                        .collect();
                    let magazine: Vec<Option<String>> = (0..size)
                        .map(|i| (i % 2 == 0).then(|| names[i].to_owned()))
                        .collect();
                    let n = BitNumbers::new(&job, &magazine, auto);
                    assert!(n.each_number_once(), "{n:?}");
                    let given: Vec<u32> = n.iter().filter_map(|(_, n)| n).collect();
                    assert!(given.iter().all(|&g| g > 0), "never T0: {n:?}");
                }
            }
        }
    }

    #[test]
    fn a_laser_or_a_drill_bank_is_never_refused_for_not_being_in_a_slot() {
        let mut laser = cut("Laser", 0);
        laser.tool.shape = crate::toolpath::ToolShape::Laser;
        let mut bank = cut("5 mm Drill", 0);
        bank.drill_bank = Some(crate::drill_bank::BankToolpath::default());
        let magazine = slots(&[Some("6 mm"), None]);
        let job = [laser, cut("6 mm", 0), cut("V-Bit", 0), bank];
        let n = BitNumbers::new(&job, &magazine, false);
        assert_eq!(
            numbers(&n),
            [
                ("Laser", Some(3)),
                ("6 mm", Some(1)),
                ("V-Bit", None),
                ("5 mm Drill", Some(4)),
            ]
        );
    }

    #[test]
    fn a_bit_not_in_the_job_says_to_save_again() {
        let n = BitNumbers::new(&[cut("6 mm", 0)], &[], false);
        assert_eq!(n.number("6 mm"), Ok(1));
        assert!(
            n.number("V-Bit")
                .unwrap_err()
                .contains("Save the toolpaths again")
        );
    }
}
