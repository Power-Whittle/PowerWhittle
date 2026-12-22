//! Save Toolpaths and Immediate Output offer only the machine's posts that fit it: its
//! controller's, for its Fourth axis (#1101).

use super::*;
use powerwhittle_machines::{Firmware, FourthAxis};

#[test]
fn save_toolpaths_offers_only_the_machines_posts_that_fit_it() {
    let mut h = Harness::new();
    let package =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../machines/genmitsu.json");
    h.install_package(&package);
    let name = |h: &Harness, file: &str| {
        h.posts()
            .entries()
            .into_iter()
            .find(|e| e.key == file)
            .unwrap()
            .name
    };
    let knife = name(&h, "grblhal_knife_c_arcs_mm.pp");
    let fluid = name(&h, "fluidnc_atc_mm.pp");
    h.edit_machine(|m| {
        m.firmware = Some(Firmware::GrblHal);
        m.set_fourth_axis(FourthAxis::Knife);
        m.posts = vec![knife.clone(), fluid.clone()];
        m.default_post = Some(knife.clone());
    });
    assert_eq!(h.app.post_choices(), [knife.clone(), fluid.clone()]);
    assert_eq!(
        h.app.fitting_post_choices(None),
        std::slice::from_ref(&knife)
    );
    assert_eq!(
        h.app.fitting_post_choices(Some(&fluid)),
        [knife, fluid],
        "a post already picked stays in the list"
    );
}
