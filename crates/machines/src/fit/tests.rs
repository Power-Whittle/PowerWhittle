use super::*;
use crate::capabilities::Filter;
use powerwhittle_post::BUILT_IN;

/// A grblHAL machine in mm (or inches), its Fourth axis as given.
fn machine(inches: bool, fourth: FourthAxis) -> Machine {
    let mut m = Machine {
        inches,
        firmware: Some(Firmware::GrblHal),
        ..Machine::default()
    };
    m.set_fourth_axis(fourth);
    m
}

/// PowerWhittle's own posts a post list on `machine` shows, by file name.
fn shown_on(machine: &Machine) -> Vec<&'static str> {
    let f = Filter::for_machine(Some(machine));
    BUILT_IN
        .iter()
        .filter(|(_, t)| f.shows("", &Capabilities::read(t)))
        .map(|(file, _)| *file)
        .collect()
}

fn caps(file: &str) -> Capabilities {
    Capabilities::read(BUILT_IN.iter().find(|(f, _)| *f == file).unwrap().1)
}

#[test]
fn a_machine_sees_only_its_controllers_posts_for_its_fourth_axis() {
    // grblHAL, no 4th axis: GRBL's flat posts in its units, arcs and straight
    let mut flat = shown_on(&machine(false, FourthAxis::None));
    flat.sort_unstable();
    assert_eq!(flat, ["grbl_arcs_mm.pp", "grbl_straight_mm.pp"]);
    // a rotary: its flat posts too, for flat jobs, and its rotary ones
    let rotary = shown_on(&machine(false, FourthAxis::Rotary));
    assert!(rotary.contains(&"grbl_arcs_mm.pp"), "{rotary:?}");
    assert!(rotary.iter().any(|f| f.contains("_wrap_")), "{rotary:?}");
    assert!(rotary.iter().all(|f| f.starts_with("grbl")), "{rotary:?}");
    assert!(
        !rotary.iter().any(|f| f.contains("_knife_c_")),
        "{rotary:?}"
    );
    // a knife: its Knife C posts only
    let mut knife = shown_on(&machine(false, FourthAxis::Knife));
    knife.sort_unstable();
    assert_eq!(
        knife,
        [
            "grblhal_knife_c_arcs_mm.pp",
            "grblhal_knife_c_straight_mm.pp"
        ]
    );
}

#[test]
fn standard_grbl_never_sees_a_fourth_axis_post() {
    for fourth in FourthAxis::ALL {
        let standard = Machine {
            firmware: Some(Firmware::Grbl),
            ..machine(false, fourth)
        };
        let mut shown = shown_on(&standard);
        shown.sort_unstable();
        assert_eq!(
            shown,
            ["grbl_arcs_mm.pp", "grbl_straight_mm.pp"],
            "{fourth:?}"
        );
    }
}

#[test]
fn fluidnc_and_mach_see_their_own_and_other_firmware_sees_every_controllers() {
    let fluid = Machine {
        firmware: Some(Firmware::FluidNc),
        ..machine(true, FourthAxis::None)
    };
    let shown = shown_on(&fluid);
    assert_ne!(shown.len(), 0);
    assert!(
        shown
            .iter()
            .all(|f| f.starts_with("fluidnc") && f.contains("_inch")),
        "{shown:?}"
    );
    let mach = Machine {
        firmware: Some(Firmware::Mach),
        ..machine(false, FourthAxis::Knife)
    };
    let shown = shown_on(&mach);
    assert_ne!(shown.len(), 0);
    assert!(
        shown
            .iter()
            .all(|f| f.starts_with("mach") && f.contains("_knife_c_")),
        "{shown:?}"
    );
    let other = Machine {
        firmware: Some(Firmware::Other),
        ..machine(false, FourthAxis::None)
    };
    assert_eq!(
        shown_on(&other).len(),
        6,
        "FluidNC, GRBL and Mach3, arcs and straight"
    );
}

#[test]
fn show_all_posts_shows_the_rest_and_someones_own_post_is_never_hidden_for_its_controller() {
    let mut f = Filter::for_machine(Some(&machine(false, FourthAxis::Knife)));
    assert!(!f.show_all, "the list opens on the posts that fit");
    let plain = caps("fluidnc_atc_mm.pp");
    assert!(!f.shows("", &plain), "another controller's flat post");
    f.show_all = true;
    assert!(
        f.shows("", &plain),
        "Show all posts: as the filters are ticked"
    );
    f.show_all = false;
    // a post of no known controller: shown whatever the machine's controller
    let theirs = Capabilities::default();
    assert!(f.shows("", &theirs));
    // but not a rotary one on a machine with no rotary
    let theirs_rotary = Capabilities {
        moves: crate::capabilities::Moves::Rotary,
        ..Capabilities::default()
    };
    assert!(!f.shows("", &theirs_rotary));
    // the units and moves tick boxes still choose among the posts that fit
    f.straight = false;
    assert!(!f.shows("", &caps("grblhal_knife_c_straight_mm.pp")));
    assert!(f.shows("", &caps("grblhal_knife_c_arcs_mm.pp")));
    // with no machine nothing is hidden for fit
    assert!(Filter::for_machine(None).shows("", &plain));
}

#[test]
fn the_list_says_what_it_holds() {
    let knife = Fit::of(&machine(false, FourthAxis::Knife));
    assert_eq!(knife.describe(), "GRBL / grblHAL posts, Knife (C)");
    let other = Fit::of(&Machine {
        firmware: Some(Firmware::Other),
        ..machine(false, FourthAxis::None)
    });
    assert_eq!(other.describe(), "Every controller's posts");
}

#[test]
fn save_toolpaths_offers_the_machines_posts_that_fit_but_never_drops_the_default_or_the_pick() {
    let library = Library::new(None);
    let db = CapabilityDb::load(&library);
    let name = |file: &str| {
        library
            .entries()
            .into_iter()
            .find(|e| e.key == file)
            .unwrap()
            .name
    };
    let (knife, plain, fluid) = (
        name("grblhal_knife_c_arcs_mm.pp"),
        name("grbl_arcs_mm.pp"),
        name("fluidnc_atc_mm.pp"),
    );
    let mut m = machine(false, FourthAxis::Knife);
    m.posts = vec![knife.clone(), plain.clone(), fluid.clone()];
    m.default_post = Some(knife.clone());
    let all = m.posts.clone();
    assert_eq!(
        fitting(Some(&m), all.clone(), None, &library, &db),
        std::slice::from_ref(&knife)
    );
    assert_eq!(
        fitting(Some(&m), all.clone(), Some(&fluid), &library, &db),
        [knife.clone(), fluid.clone()],
        "the post already picked stays"
    );
    m.default_post = Some(plain.clone());
    assert_eq!(
        fitting(Some(&m), all.clone(), None, &library, &db),
        [knife, plain],
        "the default stays"
    );
    assert_eq!(fitting(None, all.clone(), None, &library, &db), all);
}

#[test]
fn show_all_posts_shows_every_controllers_rotary_and_knife_posts_too() {
    let mut f = Filter::for_machine(Some(&machine(false, FourthAxis::None)));
    for file in [
        "grbl_wrap_y_a_mm.pp",
        "grblhal_knife_c_arcs_mm.pp",
        "fluidnc_atc_mm.pp",
    ] {
        assert!(!f.shows("", &caps(file)), "{file}: doesn't fit");
    }
    f.set_show_all(true);
    for file in [
        "grbl_wrap_y_a_mm.pp",
        "grblhal_knife_c_arcs_mm.pp",
        "fluidnc_atc_mm.pp",
    ] {
        assert!(f.shows("", &caps(file)), "{file}: Show all posts");
    }
    f.set_show_all(false);
    assert!(
        !f.shows("", &caps("grbl_wrap_y_a_mm.pp")),
        "off again: what fits"
    );
}
