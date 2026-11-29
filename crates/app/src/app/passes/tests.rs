use super::*;

#[test]
fn a_pass_dragged_stops_where_a_gap_would_be_deeper_than_the_bits_pass() {
    // passes at 3 and 6 of a 9 mm cut, a 4 mm a pass bit
    let above = [3.0, 6.0];
    assert!(
        (dragged_to(&above, 0, 1.0, 9.0, 4.0) - 2.0).abs() < 1e-9,
        "6 - 4"
    );
    assert!(
        (dragged_to(&above, 0, 5.5, 9.0, 4.0) - 4.0).abs() < 1e-9,
        "0 + 4"
    );
    assert!(
        (dragged_to(&above, 1, 4.0, 9.0, 4.0) - 5.0).abs() < 1e-9,
        "9 - 4"
    );
    assert!(
        (dragged_to(&above, 1, 6.5, 9.0, 4.0) - 6.5).abs() < 1e-9,
        "free"
    );
}

#[test]
fn a_pass_can_come_out_only_when_the_gap_left_is_one_the_bit_can_cut() {
    let above = [3.0, 6.0];
    assert!(!removable(&above, 0, 9.0, 4.0), "0 to 6 is 6 mm");
    assert!(removable(&above, 0, 9.0, 6.0));
    assert!(!removable(&above, 1, 9.0, 4.0), "3 to 9");
}

#[test]
fn spread_evenly_takes_as_many_passes_as_the_bit_needs() {
    assert_eq!(fewest(9.0, 4.0), 3);
    assert_eq!(fewest(8.0, 4.0), 2);
    assert_eq!(fewest(8.0, f64::INFINITY), 1);
}

#[test]
fn the_deepest_gap_is_found_from_the_top() {
    assert!((deepest_gap(&[2.0, 7.0, 9.0]) - 5.0).abs() < 1e-9);
    assert!((deepest_gap(&[9.0]) - 9.0).abs() < 1e-9);
}

#[test]
fn a_bit_without_a_pass_depth_has_no_most() {
    let tool = Tool {
        pass_depth: 0.0,
        ..Tool::default()
    };
    assert!(most_gap(&tool).is_infinite());
}

#[test]
fn spread_puts_that_many_even_passes_down_to_the_cut() {
    assert_eq!(spread(6.0, 4), [1.5, 3.0, 4.5, 6.0]);
    assert_eq!(spread(6.0, 0), [6.0], "never none");
}

#[test]
fn a_pass_depth_typed_sets_the_passes_and_the_count_follows() {
    let mut tool = Tool {
        pass_depth: 3.0,
        passes: vec![0.881, 1.421, 3.0],
        ..Tool::default()
    };
    set_step(&mut tool, 2.0, 3.0, false);
    assert!(
        tool.passes.is_empty(),
        "the typed depth takes the place of clicked passes"
    );
    let depths: Vec<f64> = tool.pass_depths(5.0).iter().map(|z| -z).collect();
    assert_eq!(depths, [2.0, 4.0, 5.0]);
    assert!((shown_step(&tool, &depths) - 2.0).abs() < 1e-9);
    // never deeper than the bit cuts in a pass
    set_step(&mut tool, 5.0, 3.0, true);
    assert!((tool.step - 3.0).abs() < 1e-9);
    assert!(tool.step_even);
}

#[test]
fn passes_clicked_unevenly_are_told_apart_from_even_ones() {
    assert!(even_gaps(&[2.0, 4.0, 6.0]));
    assert!(
        even_gaps(&[2.0, 4.0, 5.0]),
        "a shorter last pass is still even"
    );
    assert!(!even_gaps(&[0.881, 1.421, 2.441, 3.0]));
    assert!(even_gaps(&[6.0]));
}

#[test]
fn a_new_bit_keeps_the_toolpaths_pass_depth_only_where_it_can_cut_it() {
    let from = Tool {
        step: 2.0,
        step_even: true,
        ..Tool::default()
    };
    let mut deeper = Tool {
        pass_depth: 4.0,
        ..Tool::default()
    };
    assert!(keep_step(&from, &mut deeper));
    assert!((deeper.step - 2.0).abs() < 1e-9 && deeper.step_even);
    let mut shallower = Tool {
        pass_depth: 1.0,
        ..Tool::default()
    };
    assert!(!keep_step(&from, &mut shallower));
    assert!(shallower.step.abs() < 1e-9, "its own pass depth instead");
}
