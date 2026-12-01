use super::*;
use crate::commands::registry;
use crate::form::{arrange, fields};

fn form(id: &str) -> Vec<Field> {
    arrange(fields(&registry().get(id).unwrap().schema()))
}

fn tab(fields: &[Field], key: &str) -> FormTab {
    tab_of(fields, fields.iter().find(|f| f.key == key).unwrap())
}

#[test]
fn every_toolpath_form_is_tabbed_with_the_bit_first_and_defaults_last() {
    let mut checked = 0;
    for command in registry().iter() {
        let f = arrange(fields(&command.schema()));
        if !crate::form::picks_bits(&f) {
            continue;
        }
        checked += 1;
        let tabs = tabs_of(&f);
        // the bit first: on Bit & Depth, or, alone there, first on the toolpath's own tab
        let first = tabs.first().copied().unwrap();
        assert!(
            matches!(first, FormTab::Cutting | FormTab::Own),
            "{}",
            command.id()
        );
        assert!(
            crate::form::drawn_by_tool(&on_tab(&f, first)[0].key),
            "{}",
            command.id()
        );
        assert_eq!(tabs.last(), Some(&FormTab::Defaults), "{}", command.id());
        assert!(tabs.len() >= 2, "{}: {tabs:?}", command.id());
        assert!(tabs.windows(2).all(|w| w[0] < w[1]), "{}", command.id());
        // every setting stands on one of the form's tabs
        let shown: usize = tabs.iter().map(|&t| on_tab(&f, t).len()).sum();
        assert_eq!(shown, f.len(), "{}", command.id());
    }
    assert!(checked > 25, "only {checked} toolpath forms");
}

#[test]
fn a_pockets_settings_go_where_a_beginner_looks_for_them() {
    let pocket = form("pocket_toolpath");
    assert_eq!(tab(&pocket, "tool"), FormTab::Cutting);
    assert_eq!(tab(&pocket, "clearance_tools"), FormTab::Cutting);
    assert_eq!(tab(&pocket, "depth"), FormTab::Cutting);
    assert_eq!(tab(&pocket, AFTER_TOOL), FormTab::Where);
    assert_eq!(tab(&pocket, "strategy"), FormTab::Own);
    assert_eq!(tab(&pocket, "allowance"), FormTab::Own);
    assert_eq!(tab(&pocket, "project_onto_model"), FormTab::Where);
    assert_eq!(tab(&pocket, "name"), FormTab::Defaults);
}

#[test]
fn profiles_side_is_with_its_depth_and_its_leads_and_tabs_are_movement() {
    let profile = form("profile_toolpath");
    assert_eq!(tab(&profile, "depth"), FormTab::Cutting);
    assert_eq!(tab(&profile, "side"), FormTab::Cutting);
    assert_eq!(tab(&profile, "lead"), FormTab::Movement);
    assert_eq!(tab(&profile, "order"), FormTab::Movement);
    assert_eq!(tab(&profile, "start_at"), FormTab::Movement);
    assert_eq!(tab(&profile, "sharp_corners"), FormTab::Movement);
    assert_eq!(tab(&profile, "tabs"), FormTab::Movement);
    // Machine Vectors…, alone on Finishing, joins Movement
    assert_eq!(tab(&profile, "allowance"), FormTab::Movement);
}

#[test]
fn a_tab_with_nothing_on_it_is_left_out() {
    let pocket = form("pocket_toolpath");
    let tabs = tabs_of(&pocket);
    for t in ALL {
        let has = !on_tab(&pocket, t).is_empty();
        assert_eq!(
            tabs.contains(&t),
            has || t == FormTab::Defaults,
            "{t:?}: {tabs:?}"
        );
    }
}

#[test]
fn a_changed_setting_marks_its_tab_but_the_bit_and_name_never_do() {
    let pocket = form("pocket_toolpath");
    let defaults = registry().get("pocket_toolpath").unwrap().default_params();
    let mut params = defaults.clone();
    assert_eq!(changed_tabs(&pocket, &params, &defaults), []);
    params["name"] = "Mine".into();
    params["tool"]["name"] = "Another bit".into();
    assert_eq!(changed_tabs(&pocket, &params, &defaults), []);
    params["allowance"] = 0.5.into();
    assert_eq!(changed_tabs(&pocket, &params, &defaults), [FormTab::Own]);
    assert_eq!(changed_keys(&pocket, &params, &defaults), ["allowance"]);
    params["depth"] = 12.0.into();
    assert_eq!(
        changed_tabs(&pocket, &params, &defaults),
        [FormTab::Cutting, FormTab::Own]
    );
}

#[test]
fn a_warning_marks_the_tab_of_the_setting_it_names() {
    let pocket = form("pocket_toolpath");
    let depth = pocket
        .iter()
        .find(|f| f.key == "depth")
        .unwrap()
        .label
        .clone();
    let said = format!("The {depth} is deeper than the material");
    assert_eq!(warned_tabs(&pocket, &[&said], false), [FormTab::Cutting]);
    assert_eq!(warned_tabs(&pocket, &["Nothing to cut"], false), []);
    assert_eq!(
        warned_tabs(&pocket, &["Nothing to cut"], true),
        [FormTab::Cutting],
        "a warning about the bit marks the bit's tab"
    );
}

#[test]
fn a_tour_pointing_at_a_setting_finds_its_tab() {
    let profile = form("profile_toolpath");
    assert_eq!(tab_of_mark(&profile, "field:lead"), Some(FormTab::Movement));
    assert_eq!(tab_of_mark(&profile, "field:depth"), Some(FormTab::Cutting));
    assert_eq!(tab_of_mark(&profile, "button:Calculate"), None);
}

#[test]
fn every_toolpath_forms_own_tab_has_a_short_name() {
    let english = powerwhittle_i18n::english();
    let missing: Vec<String> = registry()
        .iter()
        .filter(|c| crate::form::picks_bits(&fields(&c.schema())))
        .map(|c| own_key(c.id()))
        .filter(|k| !english.has(k))
        .collect();
    assert!(missing.is_empty(), "add to locales/en/app.ftl: {missing:?}");
}

#[test]
fn the_cutting_order_and_stock_left_on_alone_are_movement() {
    let drilling = form("drilling_toolpath");
    assert_eq!(
        tab(&drilling, "use_vector_selection_order"),
        FormTab::Movement
    );
    let roughing = form("3d_roughing_toolpath");
    assert_eq!(
        tab(&roughing, "allowance"),
        FormTab::Movement,
        "alone, it joins Movement"
    );
}

#[test]
fn a_warning_names_a_setting_only_as_whole_words() {
    let profile = form("profile_toolpath");
    // Profile's side is called Cut: "cuts" is not it, "tabs" is the Tabs block
    let said = "This cuts the piece right out with nothing holding it. Add tabs.";
    assert_eq!(warned_tabs(&profile, &[said], false), [FormTab::Movement]);
}

#[test]
fn every_design_form_is_tabbed_shape_first_and_defaults_last() {
    let mut checked = 0;
    for command in registry().iter() {
        let f = arrange(fields(&command.schema()));
        if kind(command.id(), &f) != Some(FormKind::Design) {
            continue;
        }
        checked += 1;
        let tabs = tabs_of(&f);
        assert_eq!(tabs.last(), Some(&FormTab::Defaults), "{}", command.id());
        assert!(tabs.len() >= 2, "{}: {tabs:?}", command.id());
        assert!(tabs.iter().all(|t| DESIGN.contains(t)), "{}", command.id());
        let shown: usize = tabs.iter().map(|&t| on_tab(&f, t).len()).sum();
        assert_eq!(shown, f.len(), "{}", command.id());
    }
    assert!(checked > 12, "{checked}");
}

#[test]
fn a_design_tools_settings_go_on_shape_size_and_place_or_options() {
    let f = form("array_copy");
    assert_eq!(tab(&f, "rows"), FormTab::Shape);
    assert_eq!(tab(&f, "spacing"), FormTab::Place);
    assert_eq!(tab(&f, "x"), FormTab::Place);
    // Options would hold it alone: it joins Size & Place
    assert_eq!(tab(&f, "group_copies"), FormTab::Place);
    assert!(tabbed("array_copy", &f));
    // a short form stands on one page, its saved settings at its foot
    let f = form("draw_rectangle");
    assert!(!tabbed("draw_rectangle", &f));
    assert!(has_defaults("draw_rectangle", &f));
    let f = form("embellish");
    assert_eq!(tab(&f, "border_width"), FormTab::Shape, "its Pattern block");
    assert_eq!(tab(&f, "height"), FormTab::Place, "its 3D carving block");
    assert_eq!(tab(&f, "name"), FormTab::Options, "the component's");
    assert!(!tabbed("trace_bitmap", &form("trace_bitmap")));
    assert!(!has_defaults("layer_properties", &form("layer_properties")));
    assert!(has_defaults("draw_circle", &form("draw_circle")));
}

#[test]
fn no_tab_is_turned_to_for_one_setting() {
    let mut checked = 0;
    for command in registry().iter() {
        let f = arrange(fields(&command.schema()));
        if !tabbed(command.id(), &f) {
            continue;
        }
        checked += 1;
        let tabs = tabs_of(&f);
        let settings: Vec<FormTab> = tabs
            .iter()
            .copied()
            .filter(|&t| t != FormTab::Defaults)
            .collect();
        for &t in &settings {
            let on = on_tab(&f, t);
            // a form of one setting has nowhere to fold it
            assert!(
                on.len() > 1 || settings.len() == 1,
                "{}: {t:?} holds only {:?} ({tabs:?})",
                command.id(),
                on[0].key
            );
        }
    }
    assert!(checked > 40, "{checked}");
}

#[test]
fn drill_banks_where_folds_into_its_own_tab() {
    let f = form("drill_bank_toolpath");
    assert_eq!(
        tab(&f, AFTER_TOOL),
        FormTab::Own,
        "one setting alone gets no tab"
    );
    assert!(!tabs_of(&f).contains(&FormTab::Where));
}

#[test]
fn a_bit_alone_folds_onto_the_toolpaths_own_tab_and_stays_first() {
    let f = form("rotary_roughing_toolpath");
    assert_eq!(tab(&f, "tool"), FormTab::Own);
    assert_eq!(tabs_of(&f).first(), Some(&FormTab::Own));
    assert_eq!(on_tab(&f, FormTab::Own)[0].key, "tool");
    assert_eq!(
        warned_tabs(&f, &["Nothing to cut"], true),
        [FormTab::Own],
        "a warning about the bit marks the tab it is on"
    );
    // stock left on, alone on Finishing, joins the strategy
    assert_eq!(tab(&f, "allowance"), FormTab::Own);
}

#[test]
fn a_tab_of_one_setting_folds_into_the_neighbour_the_table_names() {
    let onto = |from: FormTab| FOLDS.iter().find(|(f, _)| *f == from).unwrap().1;
    assert_eq!(onto(FormTab::Where)[0], FormTab::Own);
    assert_eq!(onto(FormTab::Finishing)[0], FormTab::Movement);
    assert_eq!(onto(FormTab::Movement)[0], FormTab::Own);
    assert_eq!(onto(FormTab::Own), [FormTab::Cutting]);
    assert!(FOLDS.iter().all(|(f, _)| *f != FormTab::Defaults));
}

#[test]
fn a_tour_finds_a_setting_on_the_tab_it_folded_into() {
    let f = form("drill_bank_toolpath");
    assert_eq!(
        tab_of_mark(&f, &format!("field:{AFTER_TOOL}")),
        Some(FormTab::Own)
    );
}

#[test]
fn a_drawing_tool_with_its_saved_settings_hidden_has_no_defaults_tab() {
    let f = form("array_copy");
    assert_eq!(tabs_of(&f).last(), Some(&FormTab::Defaults));
    let hidden = tabs_with(&f, false);
    assert!(!hidden.contains(&FormTab::Defaults), "{hidden:?}");
    assert_eq!(hidden.len(), tabs_of(&f).len() - 1);
    // a toolpath's name stands on Defaults, so the tab stays even then
    let f = form("pocket_toolpath");
    assert_eq!(tabs_with(&f, false).last(), Some(&FormTab::Defaults));
}
