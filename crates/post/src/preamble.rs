//! The rules every post must keep before it may write a cut: the header sets the units the post
//! says it writes in and absolute positions, and the spindle is turning before the first cut.
//! A post that breaks one would move the bit somewhere the preview did not show (25.4× too
//! far, or relative to wherever it stood), or plunge into the material with the spindle
//! stopped, so it is refused when it loads rather than trusted when it writes.

use std::collections::HashMap;

/// The G- and M-codes in one template line, as `G21`, `M3`, `G91.1`: comments in round
/// brackets and the post's variables in square ones left out, leading zeros dropped
/// (`G01` is `G1`), and words written together (`G90G21`) taken apart.
fn codes(line: &str) -> Vec<String> {
    let mut plain = String::with_capacity(line.len());
    let mut depth_round = 0u32;
    let mut depth_square = 0u32;
    for c in line.chars() {
        match c {
            '(' => depth_round += 1,
            ')' => depth_round = depth_round.saturating_sub(1),
            '[' => depth_square += 1,
            ']' => depth_square = depth_square.saturating_sub(1),
            // the rest of the line is a comment
            ';' if depth_round == 0 && depth_square == 0 => break,
            _ if depth_round == 0 && depth_square == 0 => plain.push(c),
            // a gap where a variable or comment was, so the words either side stay apart
            _ => {}
        }
        if matches!(c, ')' | ']') {
            plain.push(' ');
        }
    }
    let chars: Vec<char> = plain.chars().collect();
    let mut found = vec![];
    let mut i = 0;
    while i < chars.len() {
        let letter = chars[i].to_ascii_uppercase();
        if matches!(letter, 'G' | 'M') {
            let start = i + 1;
            let mut end = start;
            while end < chars.len() && (chars[end].is_ascii_digit() || chars[end] == '.') {
                end += 1;
            }
            if end > start {
                let number: String = chars[start..end].iter().collect();
                let (whole, part) = number.split_once('.').unwrap_or((&number, ""));
                let whole = whole.trim_start_matches('0');
                let whole = if whole.is_empty() { "0" } else { whole };
                found.push(if part.is_empty() {
                    format!("{letter}{whole}")
                } else {
                    format!("{letter}{whole}.{part}")
                });
                i = end;
                continue;
            }
        }
        i += 1;
    }
    found
}

/// The codes of a block, in the order they are written.
fn block_codes(blocks: &HashMap<String, Vec<String>>, name: &str) -> Vec<String> {
    blocks
        .get(name)
        .map_or_default(|lines| lines.iter().flat_map(|l| codes(l)).collect())
}

/// Whether the spindle is turning after `codes`, given whether it was before.
fn spinning_after(codes: &[String], before: bool) -> bool {
    codes.iter().fold(before, |on, code| match code.as_str() {
        "M3" | "M4" => true,
        "M5" => false,
        _ => on,
    })
}

/// The post's blocks keep the rules above; the error says what is wrong and what to add.
/// `inches` is what the post's `UNITS` says; `written` the blocks PowerWhittle writes;
/// `laser` whether the post starts a laser in its own block (`JET_TOOL_ON`).
pub(crate) fn check(
    blocks: &HashMap<String, Vec<String>>,
    inches: bool,
    written: &[&str],
    laser: bool,
) -> Result<(), String> {
    let (unit, other, unit_name) = if inches {
        ("G20", "G21", "inches")
    } else {
        ("G21", "G20", "millimetres")
    };
    let header = block_codes(blocks, "HEADER");

    // units: set in the header, and never switched to the other one
    if !header.iter().any(|c| c == unit) {
        return Err(format!(
            "the post says it writes in {unit_name} (UNITS), but its HEADER never sets \
             {unit}: add {unit} to the HEADER so the machine reads every move in {unit_name}"
        ));
    }
    for name in written {
        if block_codes(blocks, name).iter().any(|c| c == other) {
            return Err(format!(
                "the post says it writes in {unit_name} (UNITS), but its {name} block switches \
                 to {other}: every move after it would be {} times too {}",
                "25.4",
                if inches { "short" } else { "long" }
            ));
        }
    }

    // absolute positions: set in the header, and any switch to incremental switched back
    // (G91.1, incremental arc centres, is a different code and is fine)
    let absolute_after = |codes: &[String], before: bool| {
        codes.iter().fold(before, |abs, code| match code.as_str() {
            "G90" => true,
            "G91" => false,
            _ => abs,
        })
    };
    if !absolute_after(&header, false) {
        return Err(
            "the post's HEADER does not leave the machine in absolute positions: add G90 \
             (after any G91) so every move goes where the preview shows it"
                .into(),
        );
    }
    for name in written {
        let codes = block_codes(blocks, name);
        if codes.iter().any(|c| c == "G91") && !absolute_after(&codes, true) {
            return Err(format!(
                "the post's {name} block switches to incremental positions (G91) and does not \
                 switch back: add G90 after it"
            ));
        }
    }

    // the spindle: turning when the header ends, and started again by a bit change that
    // stops it (the spindle-on block follows the bit change)
    let laser_starts = laser && spinning_after(&block_codes(blocks, "JET_TOOL_ON"), false);
    if !spinning_after(&header, false) && !laser_starts {
        return Err(
            "the post's HEADER does not start the spindle before the first cut: add M3 (or \
             M4), with the speed, after any M5"
                .into(),
        );
    }
    let change = block_codes(blocks, "TOOLCHANGE");
    let spindle_on = block_codes(blocks, "SPINDLE_ON");
    if !change.is_empty() && !spinning_after(&spindle_on, spinning_after(&change, true)) {
        return Err(
            "the post's TOOLCHANGE block stops the spindle (M5) and nothing starts it again: \
             add M3 (or M4) after it, or a SPINDLE_ON block"
                .into(),
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blocks(list: &[(&str, &[&str])]) -> HashMap<String, Vec<String>> {
        list.iter()
            .map(|(name, lines)| {
                (
                    (*name).to_owned(),
                    lines.iter().map(|l| (*l).to_owned()).collect(),
                )
            })
            .collect()
    }

    const WRITTEN: [&str; 4] = ["HEADER", "TOOLCHANGE", "SPINDLE_ON", "FOOTER"];

    fn checked(list: &[(&str, &[&str])], inches: bool) -> Result<(), String> {
        check(&blocks(list), inches, &WRITTEN, false)
    }

    #[test]
    fn words_are_read_through_comments_variables_zeros_and_run_together() {
        assert_eq!(
            codes("G00 G021 (G20 in a comment) [S] M03"),
            ["G0", "G21", "M3"]
        );
        assert_eq!(codes("G90G21G17"), ["G90", "G21", "G17"]);
        assert_eq!(codes("G91.1 ; G20 after a semicolon"), ["G91.1"]);
        assert_eq!(codes("[XH] [YH]"), Vec::<String>::new());
    }

    #[test]
    fn a_good_header_passes() {
        let ok = [
            ("HEADER", &["G94 G21 G17 G90", "[S] M3", "G4 P3"][..]),
            ("TOOLCHANGE", &["M5", "M0", "[S] M3"][..]),
            ("FOOTER", &["M5", "M30"][..]),
        ];
        assert_eq!(checked(&ok, false), Ok(()));
    }

    #[test]
    fn a_millimetre_post_with_an_inch_header_is_refused() {
        let bad = [("HEADER", &["G20 G90", "[S] M3"][..])];
        let err = checked(&bad, false).unwrap_err();
        assert!(err.contains("G21"), "{err}");
        let bad = [("HEADER", &["G21 G90", "G20", "[S] M3"][..])];
        assert!(checked(&bad, false).unwrap_err().contains("25.4"));
    }

    #[test]
    fn an_inch_post_must_set_g20() {
        let bad = [("HEADER", &["G90", "[S] M3"][..])];
        assert!(checked(&bad, true).unwrap_err().contains("G20"));
        let ok = [("HEADER", &["G20 G90", "[S] M3"][..])];
        assert_eq!(checked(&ok, true), Ok(()));
    }

    #[test]
    fn positions_must_be_absolute() {
        let missing = [("HEADER", &["G21", "[S] M3"][..])];
        assert!(checked(&missing, false).unwrap_err().contains("G90"));
        let left_incremental = [("HEADER", &["G21 G90", "G91", "[S] M3"][..])];
        assert!(checked(&left_incremental, false).is_err());
        let restored = [
            ("HEADER", &["G21 G90", "[S] M3"][..]),
            ("TOOLCHANGE", &["G91 G28 Z0", "G90", "M5", "M0", "M3"][..]),
        ];
        assert_eq!(checked(&restored, false), Ok(()));
        let not_restored = [
            ("HEADER", &["G21 G90", "[S] M3"][..]),
            ("TOOLCHANGE", &["G91 G28 Z0", "M3"][..]),
        ];
        assert!(
            checked(&not_restored, false)
                .unwrap_err()
                .contains("TOOLCHANGE")
        );
        // incremental arc centres are a different code
        let arcs = [("HEADER", &["G21 G90 G91.1", "[S] M3"][..])];
        assert_eq!(checked(&arcs, false), Ok(()));
    }

    #[test]
    fn the_spindle_must_be_turning_before_the_first_cut() {
        let none = [("HEADER", &["G21 G90"][..])];
        assert!(checked(&none, false).unwrap_err().contains("M3"));
        let stopped_again = [("HEADER", &["G21 G90", "M3", "M5"][..])];
        assert!(checked(&stopped_again, false).is_err());
        let ccw = [("HEADER", &["G21 G90", "M04"][..])];
        assert_eq!(checked(&ccw, false), Ok(()));
    }

    #[test]
    fn a_bit_change_that_stops_the_spindle_must_start_it_again() {
        let header: (&str, &[&str]) = ("HEADER", &["G21 G90", "M3"]);
        let never = [header, ("TOOLCHANGE", &["M5", "M0"][..])];
        assert!(checked(&never, false).unwrap_err().contains("TOOLCHANGE"));
        let by_spindle_on = [
            header,
            ("TOOLCHANGE", &["M5", "M0"][..]),
            ("SPINDLE_ON", &["[S] M3"][..]),
        ];
        assert_eq!(checked(&by_spindle_on, false), Ok(()));
        let automatic = [header, ("TOOLCHANGE", &["T[T] M6"][..])];
        assert_eq!(checked(&automatic, false), Ok(()));
    }

    #[test]
    fn a_laser_post_may_start_in_its_laser_block() {
        let list = [
            ("HEADER", &["G21 G90"][..]),
            ("JET_TOOL_ON", &["M4 [P]"][..]),
        ];
        assert_eq!(check(&blocks(&list), false, &WRITTEN, true), Ok(()));
        assert!(check(&blocks(&list), false, &WRITTEN, false).is_err());
    }
}
