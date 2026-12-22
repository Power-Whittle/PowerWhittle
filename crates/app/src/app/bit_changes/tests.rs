use super::*;
use files::ToolChanges;
use powerwhittle_core::Change;
use powerwhittle_core::toolpath::{Tool, Toolpath};
use powerwhittle_machines::Firmware;

/// A job with toolpaths of these names and bits, listed in this order.
fn job(toolpaths: &[(&str, &str)]) -> (Document, Vec<EntityId>) {
    let mut doc = Document::default();
    let mut c = Change::builder(&doc);
    let ids = toolpaths
        .iter()
        .map(|(name, bit)| {
            c.add_toolpath(Toolpath {
                name: (*name).into(),
                strategy: "profile_toolpath".into(),
                params: serde_json::json!({}),
                tool: Tool {
                    name: (*bit).into(),
                    ..Default::default()
                },
                vectors: vec![],
                moves: vec![],
                visible: true,
                power: vec![],
                stale: false,
                group: None,
                drill_bank: None,
                fallbacks: vec![],
                feeds: vec![],
                across: vec![],
                knife: vec![],
            })
        })
        .collect();
    doc.apply(&c.finish()).unwrap();
    (doc, ids)
}

fn machine(firmware: Firmware) -> Machine {
    Machine {
        firmware: Some(firmware),
        ..Machine::default()
    }
}

fn messages(found: &[Finding]) -> Vec<&str> {
    assert!(found.iter().all(|f| f.check == Check::BitChanges));
    found.iter().map(|f| f.message.as_str()).collect()
}

#[test]
fn one_bit_or_a_tool_changer_needs_no_reminder() {
    let (doc, ids) = job(&[("Pocket", "End Mill"), ("Profile", "End Mill")]);
    let one = findings(
        &doc,
        None,
        std::slice::from_ref(&ids),
        ToolChanges::SeparateFiles,
    );
    assert!(one.is_empty(), "{one:?}");
    let (doc, ids) = job(&[("Pocket", "End Mill"), ("Text", "V-Bit")]);
    let changer = findings(&doc, None, &[ids], ToolChanges::ToolChanger);
    assert!(changer.is_empty(), "{changer:?}");
}

#[test]
fn each_bit_changed_by_hand_is_a_reminder_to_set_z_zero_again() {
    let (doc, ids) = job(&[
        ("Pocket", "End Mill"),
        ("Text", "V-Bit"),
        ("Cut Out", "End Mill"),
    ]);
    let plan = vec![vec![ids[0]], vec![ids[1]], vec![ids[2]]];
    let found = findings(&doc, None, &plan, ToolChanges::SeparateFiles);
    let said = messages(&found);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("2 times"), "{}", said[0]);
    assert!(
        said[0].contains("End Mill, then V-Bit, then End Mill"),
        "{}",
        said[0]
    );
    assert!(said[0].contains("before running each file"), "{}", said[0]);
    assert!(said[0].contains("on top of the material"), "{}", said[0]);
    let one_file = findings(&doc, None, &[ids], ToolChanges::BySender);
    assert!(messages(&one_file)[0].contains("at each bit change"));
}

#[test]
fn one_file_on_standard_grbl_warns_the_sender_must_carry_out_m6() {
    let (doc, ids) = job(&[("Pocket", "End Mill"), ("Text", "V-Bit")]);
    let plan = [ids];
    let grbl = machine(Firmware::Grbl);
    let found = findings(&doc, Some(&grbl), &plan, ToolChanges::BySender);
    assert!(
        messages(&found)
            .iter()
            .any(|m| m.contains("refuses M6") && m.contains("sender")),
        "{found:?}"
    );
    // with no machine set up it may be standard GRBL, so it is said there too
    let unknown = findings(&doc, None, &plan, ToolChanges::BySender);
    assert!(messages(&unknown).iter().any(|m| m.contains("refuses M6")));
    // separate files, or a controller that carries out M6 itself: no such warning
    let files = findings(&doc, Some(&grbl), &plan, ToolChanges::SeparateFiles);
    assert!(!messages(&files).iter().any(|m| m.contains("refuses M6")));
    for firmware in [Firmware::GrblHal, Firmware::FluidNc, Firmware::Mach] {
        let found = findings(&doc, Some(&machine(firmware)), &plan, ToolChanges::BySender);
        assert!(
            !messages(&found).iter().any(|m| m.contains("refuses M6")),
            "{firmware:?}"
        );
    }
}

#[test]
fn a_cutting_order_changed_by_group_by_bit_is_shown_to_be_checked() {
    let (doc, ids) = job(&[
        ("Pocket", "End Mill"),
        ("Text", "V-Bit"),
        ("Cut Out", "End Mill"),
    ]);
    let grouped = files::grouped_by_bit(&doc, std::slice::from_ref(&ids), false);
    assert_eq!(grouped, vec![vec![ids[0], ids[2], ids[1]]]);
    let found = findings(&doc, None, &grouped, ToolChanges::ToolChanger);
    let said = messages(&found);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].contains("\"Pocket\", \"Cut Out\", \"Text\""),
        "{}",
        said[0]
    );
    // in list order, nothing to say
    assert_eq!(
        findings(&doc, None, &[ids], ToolChanges::ToolChanger),
        vec![]
    );
}

#[test]
fn group_by_bit_keeps_each_bits_toolpaths_in_list_order_and_merges_files_when_asked() {
    let (doc, ids) = job(&[
        ("A", "End Mill"),
        ("B", "V-Bit"),
        ("C", "End Mill"),
        ("D", "Ball Nose"),
        ("E", "V-Bit"),
    ]);
    let each: Vec<Vec<EntityId>> = ids.iter().map(|&id| vec![id]).collect();
    let apart = files::grouped_by_bit(&doc, &each, false);
    let order = |plan: &[Vec<EntityId>]| plan.iter().flatten().copied().collect::<Vec<_>>();
    assert_eq!(order(&apart), [ids[0], ids[2], ids[1], ids[4], ids[3]]);
    assert_eq!(apart.len(), 5);
    let merged = files::grouped_by_bit(&doc, &each, true);
    assert_eq!(
        merged,
        vec![vec![ids[0], ids[2]], vec![ids[1], ids[4]], vec![ids[3]]]
    );
}
