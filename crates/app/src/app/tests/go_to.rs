//! Go to, beside what the checks before cutting find: every place a button can go opens,
//! with its setting in sight and ringed until it is changed or closed.

use super::*;
use crate::marks;
use powerwhittle_core::preflight::{Check, Finding, Place, Severity};
use powerwhittle_machines::Setting;

/// The open job as one turned on a cylinder along X.
fn on_a_cylinder(h: &mut Harness) {
    use powerwhittle_core::document::{Along, Job};
    h.given_document(|d| d.job = Job::rotary(300.0, 50.0, Along::X));
}

/// The only toolpath of [`analysing`]'s job.
fn profile(h: &Harness) -> EntityId {
    *h.doc().toolpaths.keys().next().unwrap()
}

/// What `check` found of `toolpath`.
fn found(check: Check, toolpath: Option<EntityId>) -> Finding {
    Finding::warning(check, "Look here".to_owned()).about(toolpath)
}

/// Frames until what is ringed is in sight; fails when it never is.
fn until_seen(h: &mut Harness, what: &str) {
    for _ in 0..30 {
        h.frame(vec![]);
        if !marks::seeking(&h.ctx) {
            return;
        }
    }
    panic!("{what} never came into sight");
}

/// Save Toolpaths, open on checks that found `found`.
fn save_toolpaths_finding(found: Finding) -> Harness {
    let mut h = ready_for_output();
    h.given_machine();
    let found = found.about(Some(profile(&h)));
    h.invoke("save_toolpaths");
    let form = h.save_form();
    let post = h.form_post(&form).unwrap();
    h.given_checks_found(&form, &post, vec![found]);
    h.frame(vec![]);
    h.frame(vec![]);
    h
}

fn press(h: &mut Harness, button: &str) {
    let at = h
        .text_at(button)
        .unwrap_or_else(|| panic!("no {button} button: {:?}", h.texts()));
    h.click(at, Modifiers::NONE);
    h.frame(vec![]);
}

#[test]
fn go_to_toolpath_closes_save_toolpaths_and_opens_the_form_with_the_bit_ringed() {
    let mut h = save_toolpaths_finding(Finding::warning(Check::ChipLoad, "Too fast".into()));
    let id = profile(&h);
    press(&mut h, "Go to toolpath");
    assert!(!h.save_form_open(), "out of the way");
    assert_eq!(h.form_id(), Some("profile_toolpath"));
    assert_eq!(h.form_editing(), Some(id), "that toolpath, not a new one");
    assert!(marks::spotlit(&h.ctx, "field:tool"));
    until_seen(&mut h, "the bit");
    assert_eq!(h.status_message(), "Too fast", "what to do is still said");
}

#[test]
fn what_could_damage_the_machine_has_its_go_to_as_well() {
    let damage = Finding::damage(Check::SpindleRange, "30,000 rpm".into());
    assert_eq!(damage.severity, Severity::Damage);
    let mut h = save_toolpaths_finding(damage);
    assert!(h.text_at("Go to toolpath").is_some());
    press(&mut h, "Go to Machine Configuration");
    assert!(h.machine_window_open());
    assert!(marks::spotlit(&h.ctx, Setting::Spindle.mark()));
}

#[test]
fn analyse_goes_there_too() {
    let mut h = analysing();
    h.frame(vec![]);
    for _ in 0..200 {
        if h.texts().iter().any(|t| t.starts_with("Go to ")) {
            break;
        }
        h.finish_slow_job();
        h.frame(vec![]);
    }
    let button = (h.texts().into_iter())
        .find(|t| t.starts_with("Go to "))
        .expect("a generic bit is something to look at");
    press(&mut h, &button);
    assert!(h.form_id().is_some() || h.machine_window_open());
}

#[test]
fn a_reminder_with_nothing_to_change_has_no_button() {
    let h = save_toolpaths_finding(Finding::warning(
        Check::BitChanges,
        "Zero each new bit".into(),
    ));
    assert!(h.text_at("⚠ Zero each new bit").is_some());
    assert!(!h.texts().iter().any(|t| t.starts_with("Go to ")));
}

#[test]
fn recalculate_makes_the_toolpath_again_and_stays_in_save_toolpaths() {
    let mut h = ready_for_output();
    let id = profile(&h);
    move_first_vector(&mut h);
    assert!(h.doc().toolpaths[&id].stale);
    h.invoke("save_toolpaths");
    let (form, finding) = (h.save_form(), found(Check::UpToDate, Some(id)));
    let post = h.form_post(&form).unwrap();
    h.given_checks_found(&form, &post, vec![finding]);
    h.frame(vec![]);
    h.frame(vec![]);
    // moving the square asks about the toolpath too, over the window
    press(&mut h, "Not Now");
    press(&mut h, "Recalculate");
    h.finish_slow_job();
    h.frame(vec![]);
    assert!(h.save_form_open(), "the checks run again here");
    assert!(!h.doc().toolpaths[&id].stale, "made again");
    assert_eq!(h.form_id(), None);
}

#[test]
fn go_to_then_calculate_then_save_again_checks_the_new_toolpath() {
    let mut h = save_toolpaths_finding(Finding::warning(Check::Spoilboard, "Too deep".into()));
    let id = profile(&h);
    let before = h.doc().toolpaths.len();
    press(&mut h, "Go to toolpath");
    until_seen(&mut h, "the depth");
    assert!(marks::spotlit(&h.ctx, "field:depth"));

    h.set_form_value("/depth", serde_json::json!(1.25));
    h.calculate_form();
    h.finish_slow_job();
    h.frame(vec![]);
    assert!(!marks::spotlit(&h.ctx, "field:depth"), "the ring is off");
    assert_eq!(
        h.doc().toolpaths.len(),
        before,
        "changed, not made beside it"
    );
    assert_eq!(h.doc().toolpaths[&id].params["depth"], 1.25);

    h.invoke("save_toolpaths");
    h.frame(vec![]);
    h.finish_slow_job();
    h.frame(vec![]);
    assert!(h.first_checks_done(), "checked as it is now");
    assert!(
        h.text_at("Too deep").is_none(),
        "what was found before is gone"
    );
}

#[test]
fn use_fills_in_the_machines_own_feed_for_that_toolpath_only() {
    use powerwhittle_core::preflight::Instead;
    let fast = Finding::warning(Check::MachineSpeeds, "Too fast".into());
    let mut h = save_toolpaths_finding(fast.instead(Instead::Feed(321.0)));
    let id = profile(&h);
    let made = h.doc().toolpaths[&id].clone();
    press(&mut h, "Use 321 mm/min");
    until_seen(&mut h, "the bit");
    for _ in 0..5 {
        h.frame(vec![]);
    }
    assert!(!h.save_form_open(), "out of the way");
    assert!(marks::spotlit(&h.ctx, "field:tool"), "still ringed");
    assert!(
        h.status_message().contains("Press Calculate"),
        "{}",
        h.status_message()
    );
    assert_eq!(h.doc().toolpaths[&id], made, "nothing until Calculate");

    h.calculate_form();
    h.finish_slow_job();
    assert_eq!(h.doc().toolpaths[&id].tool.feed_rate, 321.0);
    let listed = h.library_bit(&made.tool.name).expect("in the Bit Library");
    assert_ne!(listed.feed_rate, 321.0, "the bit itself is as it was");
}

#[test]
fn use_ends_the_cut_at_the_bottom_of_the_material() {
    use powerwhittle_core::preflight::Instead;
    let mut h = analysing();
    let id = profile(&h);
    let deep = found(Check::Spoilboard, Some(id)).instead(Instead::MaterialDepth);
    assert!(!h.use_offered(&deep), "it does not go past the bottom");
    let thickness = h.doc().job.thickness;
    h.given_document(|d| {
        d.toolpaths.get_mut(&id).unwrap().params["depth"] = (thickness + 3.0).into();
    });
    assert!(h.use_offered(&deep));
    h.use_instead(&deep);
    until_seen(&mut h, "the depth");
    assert_eq!(h.form_value("depth").as_f64(), Some(thickness));
    assert!(marks::spotlit(&h.ctx, "field:depth"));
}

#[test]
fn the_ring_comes_off_once_the_setting_is_changed_or_the_form_closes() {
    let mut h = analysing();
    let id = Some(profile(&h));
    h.go_to(&found(Check::Spoilboard, id), Place::Depth);
    until_seen(&mut h, "the depth");
    for _ in 0..5 {
        h.frame(vec![]);
    }
    assert!(marks::spotlit(&h.ctx, "field:depth"), "until changed");
    h.set_form_value("/depth", serde_json::json!(1.25));
    h.frame(vec![]);
    assert!(!marks::spotlit(&h.ctx, "field:depth"), "changed");

    h.go_to(&found(Check::Spoilboard, id), Place::Depth);
    assert_eq!(
        h.form_value("depth"),
        &serde_json::json!(1.25),
        "what was typed in the open form is kept"
    );
    until_seen(&mut h, "the depth again");
    h.close_form();
    h.frame(vec![]);
    assert!(!marks::spotlit(&h.ctx, "field:depth"), "closed");
}

#[test]
fn once_seen_the_person_can_turn_to_another_tab() {
    use crate::form::form_tabs::FormTab;
    let mut h = analysing();
    let id = Some(profile(&h));
    h.go_to(&found(Check::LooseParts, id), Place::Tabs);
    until_seen(&mut h, "the tabs");
    assert_eq!(h.form_tab_shown(), FormTab::Movement);
    h.form_tab(FormTab::Cutting);
    assert_eq!(h.form_tab_shown(), FormTab::Cutting, "not turned back");
    assert!(marks::spotlit(&h.ctx, "field:tabs"), "still ringed there");
}

#[test]
fn going_to_machine_configuration_keeps_what_is_being_edited_there() {
    let mut h = analysing();
    h.given_machine();
    h.go_to(&found(Check::Bed, None), Place::MachineBed);
    until_seen(&mut h, "the bed's size");
    h.edit_machine_window(|m| m.name = "Half done".into());
    h.go_to(&found(Check::ZTravel, None), Place::MachineZ);
    until_seen(&mut h, "Z travel");
    h.edit_machine_window(|m| {
        assert_eq!(m.name, "Half done");
        m.depth += 10.0;
    });
    h.frame(vec![]);
    assert!(!marks::spotlit(&h.ctx, Setting::ZTravel.mark()), "changed");
}

#[test]
fn every_setting_of_machine_configuration_comes_into_sight() {
    let places = [
        Place::MachineBed,
        Place::MachineZ,
        Place::MachineSpindle,
        Place::MachineRotary,
        Place::MachineToolChanger,
        Place::MachineBitChanges,
        Place::MachineFirmware,
    ];
    assert_eq!(places.len(), Setting::ALL.len());
    for place in places {
        let mut h = analysing();
        h.given_machine();
        h.edit_machine(|m| {
            m.firmware = Some(powerwhittle_machines::Firmware::GrblHal);
            m.rotary = true;
            // its section starts folded
            m.rotary_axis.centre_set = true;
        });
        h.go_to(&found(Check::Bed, None), place);
        until_seen(&mut h, &format!("{place:?}"));
    }
}

#[test]
fn every_place_in_job_setup_and_material_setup_comes_into_sight() {
    for place in [
        Place::MaterialSize,
        Place::Clearance,
        Place::Zero,
        Place::CylinderDirection,
    ] {
        let mut h = analysing();
        if place == Place::CylinderDirection {
            on_a_cylinder(&mut h);
        }
        h.go_to(&found(Check::Zeroing, None), place);
        assert!(marks::seeking(&h.ctx), "{place:?} rings a setting");
        until_seen(&mut h, &format!("{place:?}"));
    }
    // a rotary job's zero is another setting
    let mut h = analysing();
    on_a_cylinder(&mut h);
    h.go_to(&found(Check::Zeroing, None), Place::Zero);
    assert!(marks::spotlit(&h.ctx, "field:rotary_z_zero"));
    until_seen(&mut h, "the rotary zero");
}

#[test]
fn every_toolpath_form_shows_each_setting_gone_to() {
    let registry = crate::commands::registry();
    let (mut rung, mut no_bit, mut no_depth) = (0, vec![], vec![]);
    for command in registry.iter() {
        let id = command.id();
        if !id.ends_with("_toolpath") {
            continue;
        }
        for place in [
            Place::Bit,
            Place::Depth,
            Place::Entry,
            Place::Tabs,
            Place::OntoModel,
        ] {
            let mut h = analysing();
            h.invoke(id);
            if h.form_id() != Some(id) {
                continue;
            }
            h.ring_setting(super::super::go_to::form_keys(place));
            if !marks::seeking(&h.ctx) {
                match place {
                    Place::Bit => no_bit.push(id),
                    Place::Depth => no_depth.push(id),
                    _ => {}
                }
                continue;
            }
            rung += 1;
            until_seen(&mut h, &format!("{id}'s {place:?}"));
        }
    }
    assert!(rung > 20, "only {rung}");
    // made from other toolpaths, with no bit or depth of their own: their form opens as it is
    no_bit.sort_unstable();
    assert_eq!(
        no_bit,
        [
            "array_copy_toolpath",
            "duplicate_toolpath",
            "merged_toolpath",
            "reorder_toolpath",
            "ungroup_merged_toolpath"
        ]
    );
    no_depth.retain(|id| !no_bit.contains(id));
    no_depth.sort_unstable();
    // as deep as the model, the round part or the laser's power goes, not a depth set
    assert_eq!(
        no_depth,
        [
            "3d_finishing_toolpath",
            "3d_pencil_toolpath",
            "3d_roughing_toolpath",
            "drag_knife_toolpath",
            "laser_cut_fill_toolpath",
            "laser_picture_toolpath",
            "moulding_toolpath",
            "rotary_details_toolpath",
            "rotary_finishing_toolpath",
            "rotary_lathe_toolpath",
            "rotary_locked_angles_toolpath",
            "rotary_machining_toolpath",
            "rotary_roughing_toolpath",
            "rounding_toolpath",
        ]
    );
}

#[test]
fn a_cut_into_a_clamp_lights_the_toolpath_and_that_clamp_only() {
    let mut h = analysing();
    h.given_machine();
    let zone = |name: &str, x: f64| powerwhittle_machines::machine::Zone {
        x,
        y: 0.0,
        width: 20.0,
        height: 60.0,
        name: name.to_owned(),
        stands: 30.0,
    };
    h.edit_machine(|m| m.keep_out = vec![zone("Near", 30.0), zone("Far", 150.0)]);
    assert!(h.sync_machine_keep_out());
    let id = profile(&h);
    h.go_to(&found(Check::KeepOut, Some(id)), Place::KeepOut);
    h.frame(vec![]);
    assert_eq!(h.selected_toolpath(), Some(id));
    assert!(marks::spotlit(&h.ctx, &marks::zone("Near")));
    assert!(!marks::spotlit(&h.ctx, &marks::zone("Far")));
    // the job changed: the light has done its work
    h.rectangle(200.0, 10.0, 20.0, 20.0);
    h.frame(vec![]);
    assert!(!marks::spotlit(&h.ctx, &marks::zone("Near")));
}

#[test]
fn a_toolpath_deleted_since_the_checks_ran_goes_nowhere() {
    let mut h = analysing();
    h.go_to(&found(Check::ChipLoad, Some(EntityId(9_999))), Place::Bit);
    h.frame(vec![]);
    assert_eq!(h.form_id(), None);
    assert!(!marks::seeking(&h.ctx));
}
