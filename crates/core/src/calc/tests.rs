use super::*;

/// A box that is no length (a count, an angle): sums only.
const JOB: Values = Values {
    width: 600.0,
    height: 300.0,
    thickness: 18.0,
    variables: std::collections::BTreeMap::new(),
    units: None,
};

/// A length box in inches, on 24 × 12 × 3/4 in material.
const INCH: Values = Values {
    width: 24.0,
    height: 12.0,
    thickness: 0.75,
    variables: std::collections::BTreeMap::new(),
    units: Some(25.4),
};

/// A length box in millimetres, on 600 × 300 × 18 mm material.
const MM: Values = Values {
    width: 600.0,
    height: 300.0,
    thickness: 18.0,
    variables: std::collections::BTreeMap::new(),
    units: Some(1.0),
};

fn calc(text: &str) -> Option<f64> {
    evaluate(text, &JOB)
}

fn near(text: &str, values: &Values, want: f64) {
    match work_out(text, values) {
        Ok(got) => assert!(
            (got - want).abs() < 1e-9 * want.abs().max(1.0),
            "{text:?} came to {got}, not {want}"
        ),
        Err(why) => panic!("{text:?} was refused: {why:?}"),
    }
}

fn refused(text: &str, values: &Values) -> Problem {
    match work_out(text, values) {
        Ok(got) => panic!("{text:?} came to {got}, but should be refused"),
        Err(why) => why,
    }
}

#[test]
fn sums_follow_the_usual_order() {
    assert_eq!(calc("12.5"), Some(12.5));
    assert_eq!(calc("3+(4/5)"), Some(3.8));
    assert_eq!(calc("2 + 3 * 4 ="), Some(14.0));
    assert_eq!(calc("-2^2"), Some(-4.0));
    assert_eq!(calc("2^3^2"), Some(512.0));
    assert_eq!(calc("(1+2)*-3"), Some(-9.0));
    assert_eq!(calc("2 × 3 ÷ 4 − 1"), Some(0.5), "the signs as printed");
}

#[test]
fn a_third_three_times_is_one() {
    near("1/3 + 1/3 + 1/3", &INCH, 1.0);
}

#[test]
fn letters_stand_for_the_material_and_constants() {
    assert_eq!(calc("w/2="), Some(300.0));
    assert_eq!(calc("H*2"), Some(600.0));
    assert_eq!(calc("t-0.25"), Some(17.75));
    assert_eq!(calc("x+y+z"), Some(918.0));
    assert!((calc("P*10^2").unwrap() - 314.159_265).abs() < 1e-5);
}

#[test]
fn the_material_has_words_as_well_as_letters() {
    assert_eq!(calc("thickness - 2"), Some(16.0));
    assert_eq!(calc("Width/2 + height"), Some(600.0));
    assert!((calc("pi*2").unwrap() - std::f64::consts::TAU).abs() < 1e-12);
}

#[test]
fn a_unit_after_a_number_converts_it_to_the_boxs_units() {
    near("1.25\"", &INCH, 1.25);
    near("1.25in", &INCH, 1.25);
    near("1.25 in", &INCH, 1.25);
    near("2'", &INCH, 24.0);
    near("2ft", &INCH, 24.0);
    near("25.4mm", &INCH, 1.0);
    near("2.54cm", &INCH, 1.0);
    near("1m", &INCH, 1000.0 / 25.4);
    near("1\"", &MM, 25.4);
    near("2'", &MM, 609.6);
    near("1m + 250mm", &MM, 1250.0);
    near("1-1/4m", &MM, 1250.0);
    near("3mm", &MM, 3.0);
}

#[test]
fn curly_quotes_are_the_same_as_straight_ones() {
    near("1.5″", &INCH, 1.5);
    near("1.5”", &INCH, 1.5);
    near("2′", &INCH, 24.0);
    near("2’", &INCH, 24.0);
}

#[test]
fn units_are_converted_before_the_sum_is_worked_out() {
    // a bare number in a + or − is in the box's units
    near("1\" + 2", &MM, 27.4);
    near("2' + 6", &INCH, 30.0);
    near("T - 1/8\"", &INCH, 0.625);
    // beside × or ÷ it is a count
    near("2 * 3\"", &INCH, 6.0);
    near("2 * 3\"", &MM, 152.4);
    near("W / 2", &INCH, 12.0);
    near("(1 + 2)\"", &INCH, 3.0);
}

#[test]
fn a_prefix_says_which_units_to_work_in() {
    near("in|1 + 1/2", &MM, 38.1);
    near("m|1 + 250mm", &MM, 1250.0);
    near("mm|10 + 1\"", &INCH, 35.4 / 25.4);
    near("in|1.25\" * W", &MM, 1.25 * 600.0);
    near("in| 2 * 3\"", &MM, 152.4);
    // the material's size is converted into the working units like any other length
    near("in|W", &MM, 600.0);
    // a ratio of two lengths is a plain number, the same in any units
    near("W / H", &MM, 2.0);
    near("in|W / H", &MM, 2.0);
}

#[test]
fn multiplying_two_lengths_needs_a_prefix() {
    // in an inch box this would be 30 in, but 762 in a mm one: the job's units would change it
    assert_eq!(refused("1.25\" * W", &INCH), Problem::NeedsWorkingUnits);
    assert_eq!(refused("W * H", &MM), Problem::NeedsWorkingUnits);
    assert_eq!(refused("2\"^2", &MM), Problem::NeedsWorkingUnits);
    assert!(
        refused("W * H", &MM)
            .words()
            .contains("Start with in| or mm|")
    );
}

#[test]
fn a_length_in_a_long_sum_comes_out_a_length() {
    // 1.25 in × the width, take away an eighth of 3 mm × 2 ft, worked in metres
    let want = (0.031_75 * 0.6 - 0.003 * 0.6096 * 0.125) * 1000.0;
    near("m|(1.25\"*w) - (3mm*2')*.125", &MM, want);
}

#[test]
fn a_unit_after_a_bracket_that_has_units_already_is_refused() {
    assert!(matches!(
        refused("(1\" + 2)\"", &INCH),
        Problem::UnitsTwice(_)
    ));
    assert!(matches!(refused("W\"", &INCH), Problem::UnitsTwice(_)));
    assert!(matches!(
        refused("m|(1.25\"*w)\"-((3mm*2')*.125)", &MM),
        Problem::UnitsTwice(_)
    ));
}

#[test]
fn written_together_is_one_quantity_and_spaces_separate() {
    near("3-1/2\"", &INCH, 3.5);
    near("3 - 1/2\"", &INCH, 2.5);
    near("1-1/2", &INCH, 1.5);
    near("1 - 1/2", &INCH, 0.5);
    near("10-1/4", &INCH, 10.25);
    near("1/2\"", &INCH, 0.5);
    near("3/4 in", &INCH, 0.75);
    near("-1-1/2\"", &INCH, -1.5);
    // a letter can't start a mixed number: T minus an eighth
    near("T-1/8\"", &INCH, 0.625);
}

#[test]
fn feet_then_inches_side_by_side_add_up_like_a_tape() {
    near("2' 3-1/2\"", &INCH, 27.5);
    near("2'3\"", &INCH, 27.0);
    near("1ft 6in", &MM, 457.2);
}

#[test]
fn anything_else_side_by_side_needs_a_times_sign() {
    assert!(matches!(refused("1 1/2\"", &INCH), Problem::SideBySide(..)));
    assert!(matches!(refused("2 w", &INCH), Problem::SideBySide(..)));
    assert!(matches!(refused("2w", &INCH), Problem::SideBySide(..)));
    assert!(matches!(refused("2(3)", &JOB), Problem::SideBySide(..)));
    assert!(matches!(refused("2\" 3'", &INCH), Problem::SideBySide(..)));
    match refused("2 w", &INCH) {
        Problem::SideBySide(a, b) => assert_eq!((a.as_str(), b.as_str()), ("2", "w")),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_box_that_is_no_length_takes_no_units() {
    assert_eq!(refused("2\"", &JOB), Problem::NotALength);
    assert_eq!(refused("in|2", &JOB), Problem::NotALength);
}

#[test]
fn a_prefix_must_be_a_unit() {
    assert_eq!(refused("x|2", &INCH), Problem::UnknownUnits("x".to_owned()));
}

#[test]
fn a_unit_alone_is_no_number() {
    assert!(matches!(refused("m", &MM), Problem::UnitAlone(_)));
    assert!(matches!(refused("2 * \"", &MM), Problem::UnitAlone(_)));
}

#[test]
fn i_and_m_no_longer_convert() {
    assert!(matches!(refused("2*M", &MM), Problem::NoVariable(_)));
    assert_eq!(
        refused("25.4*i", &INCH),
        Problem::NoVariable("i".to_owned())
    );
    let mine = Values {
        variables: [("I".to_owned(), 3.0), ("M".to_owned(), 5.0)].into(),
        ..MM
    };
    near("I + M", &mine, 8.0);
}

#[test]
fn document_variables_go_in_braces() {
    let values = Values {
        variables: [("depth".to_owned(), 6.0), ("Pass_2".to_owned(), 1.5)].into(),
        ..JOB
    };
    assert_eq!(evaluate("{depth}*2", &values), Some(12.0));
    assert_eq!(evaluate("{depth}-{Pass_2}+t", &values), Some(22.5));
    assert_eq!(evaluate("{missing}", &values), None);
    assert_eq!(evaluate("{depth", &values), None);
    assert_eq!(
        work_out("{de\"pth}", &values),
        Err(Problem::QuoteInName("de\"pth".to_owned()))
    );
}

#[test]
fn a_variable_is_used_by_its_whole_name() {
    let values = Values {
        variables: [
            ("depth".to_owned(), 6.0),
            ("Pass_2".to_owned(), 1.5),
            ("e".to_owned(), 2.0),
        ]
        .into(),
        ..JOB
    };
    assert_eq!(evaluate("depth*2", &values), Some(12.0));
    assert_eq!(evaluate("depth - Pass_2 + t", &values), Some(22.5));
    assert_eq!(evaluate("DEPTH/2", &values), Some(3.0), "any case");
    assert_eq!(
        evaluate("(depth+{depth})/4", &values),
        Some(3.0),
        "braces still do"
    );
    // never letters multiplied together, and never 1 for a name that is no variable
    assert_eq!(
        work_out("whelm", &values),
        Err(Problem::NoVariable("whelm".to_owned()))
    );
    assert!(
        work_out("depths", &values)
            .unwrap_err()
            .words()
            .contains("No variable called depths")
    );
}

#[test]
fn anything_else_is_not_a_number() {
    for bad in ["", "2+", "(1", "1)", "q", "1..2", "1/0", "abc", "2|3"] {
        assert_eq!(calc(bad), None, "{bad:?}");
    }
    assert_eq!(work_out("(1", &JOB), Err(Problem::MissingBracket));
    assert_eq!(work_out("1/0", &JOB), Err(Problem::DividedByZero));
    assert_eq!(work_out("  ", &JOB), Err(Problem::Empty));
}

fn sums(list: &[(&str, &str)]) -> std::collections::BTreeMap<String, String> {
    list.iter()
        .map(|(n, s)| ((*n).to_owned(), (*s).to_owned()))
        .collect()
}

#[test]
fn variables_are_worked_out_from_each_other_in_any_order() {
    let worked = resolve(
        &sums(&[
            ("pocket", "depth / 2"),
            ("depth", "thickness - 2"),
            ("margin", "6"),
            ("inside", "width - 2*margin"),
        ]),
        &MM,
    )
    .unwrap();
    assert_eq!(worked["depth"], 16.0);
    assert_eq!(worked["pocket"], 8.0);
    assert_eq!(worked["inside"], 588.0);
    assert_eq!(worked["margin"], 6.0);
}

#[test]
fn a_variable_may_be_written_with_units() {
    let worked = resolve(&sums(&[("margin", "1/4\""), ("gap", "1-1/2 mm")]), &MM).unwrap();
    assert!((worked["margin"] - 6.35).abs() < 1e-9);
    assert!((worked["gap"] - 1.5).abs() < 1e-9);
}

#[test]
fn variables_chain_and_a_letter_named_is_the_variable_not_the_material() {
    let worked = resolve(
        &sums(&[("X", "3"), ("y", "2"), ("Q", "X + y"), ("A", "Q + y")]),
        &JOB,
    )
    .unwrap();
    assert_eq!(worked["Q"], 5.0);
    assert_eq!(worked["A"], 7.0);
    // a letter no variable has still means the material
    let t = resolve(&sums(&[("d", "t / 2")]), &JOB).unwrap();
    assert_eq!(t["d"], 9.0);
    let looped = resolve(&sums(&[("x", "y + 1"), ("y", "x")]), &JOB).unwrap_err();
    assert!(looped.contains("each other"), "{looped}");
}

#[test]
fn a_variable_that_cannot_be_worked_out_says_why() {
    let loop_ = resolve(&sums(&[("a", "b + 1"), ("b", "a * 2")]), &JOB).unwrap_err();
    assert!(loop_.contains("each other"), "{loop_}");
    let own = resolve(&sums(&[("a", "a + 1")]), &JOB).unwrap_err();
    assert!(
        own.contains("each other") || own.contains("itself"),
        "{own}"
    );
    let missing = resolve(&sums(&[("a", "depht * 2")]), &JOB).unwrap_err();
    assert!(missing.contains("depht"), "{missing}");
    let bad = resolve(&sums(&[("a", "2 +")]), &JOB).unwrap_err();
    assert!(bad.contains("isn't a number or a sum"), "{bad}");
    let lengths = resolve(&sums(&[("a", "W * H")]), &MM).unwrap_err();
    assert!(lengths.contains("in|"), "{lengths}");
}

#[test]
fn the_material_constants_and_units_are_kept_for_themselves() {
    for name in [
        "Thickness",
        "pi",
        "WIDTH",
        "height",
        "T",
        "z",
        "W",
        "h",
        "P",
        "in",
        "IN",
        "ft",
        "mm",
        "cm",
        "m",
        "a\"",
        "b'",
        "c″",
        "d’",
    ] {
        assert!(is_taken(name), "{name}");
    }
    // I and M meant inches and millimetres once; x and y are free to be one's own
    for name in ["depth", "d", "x", "Y", "i", "I", "M", "width2", "inch"] {
        assert!(!is_taken(name), "{name}");
    }
}

#[test]
fn renaming_reaches_every_use_of_a_name_and_nothing_else() {
    assert_eq!(
        rename_in("T-1/8\" + {t} * 2in", &[("T", "T_1")]),
        "T_1-1/8\" + {T_1} * 2in"
    );
    assert_eq!(
        rename_in("depth2 + 2depth", &[("depth", "cut")]),
        "depth2 + 2depth"
    );
}

#[test]
fn the_names_a_formula_uses_leave_out_units_and_numbers() {
    let mut names = names_in("m|depth + 2mm + {pass} - 1.5in + W");
    names.sort();
    assert_eq!(names, ["depth", "pass"]);
}
