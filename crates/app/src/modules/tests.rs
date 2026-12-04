use super::*;
use crate::tool_model::ToolModel;

/// An add-ons folder holding a module `id` (signed or not) with `tools` in its
/// `module.toml`, and a gadget add-on beside it.
fn addons_with(name: &str, modules: &[(&str, bool, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("pw-app-modules-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let add = |id: &str, kind: &str, signed: bool, module: Option<&str>| {
        let folder = dir.join(id);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(
            folder.join("addon.toml"),
            format!(
                "id = \"{id}\"\nname = \"{id} name\"\nkind = \"{kind}\"\nversion = \"1.0.0\"\n\
                 program = \"run-me\""
            ),
        )
        .unwrap();
        std::fs::write(
            folder.join("installed.json"),
            format!(
                r#"{{"repo":{{"owner":"o","name":"{id}"}},"tag":"v1.0.0","version":"1.0.0","signed":{signed}}}"#
            ),
        )
        .unwrap();
        if let Some(module) = module {
            std::fs::write(folder.join("module.toml"), module).unwrap();
        }
    };
    for (id, signed, tools) in modules {
        add(id, MODULE, *signed, Some(&format!("protocol = 1\n{tools}")));
    }
    add("gadgets", "gadget", true, None);
    dir
}

fn tool(id: &str, page: &str, group: &str, after: Option<&str>) -> String {
    let after = after.map_or_else(String::new, |a| format!("after = \"{a}\"\n"));
    format!(
        "[[tool]]\nid = \"{id}\"\nname = \"{id} tool\"\ntooltip = \"Does {id} to the selection\"\n\
         page = \"{page}\"\ngroup = \"{group}\"\n{after}icon = \"{id}.png\"\nform = \"create\"\n"
    )
}

#[test]
fn modules_are_found_among_the_add_ons_by_their_kind() {
    let dir = addons_with("found", &[("frames", true, ""), ("stranger", false, "")]);
    let found = from_addons(&dir);
    let ids: Vec<(&str, bool)> = found.iter().map(|f| (f.id.as_str(), f.signed)).collect();
    assert_eq!(ids, [("frames", true), ("stranger", false)]);
    assert_eq!(found[0].name, "frames name");
    assert_eq!(found[0].program.as_deref(), Some("run-me"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_modules_tools_join_their_groups_and_are_named_and_described_like_any_tool() {
    let tools = [
        tool("frame", "design", "Create Vectors", Some("draw_star")),
        tool("bore", "toolpaths", "Holes", None),
        tool("shape", "design", "Shape Creation", None),
    ]
    .concat();
    let dir = addons_with("placed", &[("frames", true, &tools)]);
    std::fs::write(dir.join("frames/frame.png"), "picture").unwrap();
    let mut registry = Registry::default();
    let mut toolbar = Toolbar::new();
    let loaded = load(&mut registry, &mut toolbar, &from_addons(&dir));
    assert!(loaded.problems.is_empty(), "{:?}", loaded.problems);
    assert_eq!(loaded.modules[0].name, "frames name");

    let create = toolbar
        .groups
        .iter()
        .find(|g| g.name == "Create Vectors")
        .unwrap();
    let star = create.tools.iter().position(|t| *t == "draw_star").unwrap();
    assert_eq!(
        create.tools[star + 1],
        "module_frames_frame",
        "right after Draw Star"
    );
    let holes = toolbar
        .toolpath_groups
        .iter()
        .find(|g| g.name == "Holes")
        .unwrap();
    assert_eq!(
        holes.tools.last(),
        Some(&"module_frames_bore"),
        "last without an after"
    );
    let shapes = toolbar
        .modeling_groups
        .iter()
        .find(|g| g.name == "Shape Creation");
    assert!(shapes.unwrap().tools.contains(&"module_frames_shape"));

    // every layout reads the same tool model, which now holds them as its own
    let model = ToolModel::new(&toolbar);
    assert_eq!(
        model.kind_of("module_frames_bore"),
        crate::pages::Page::Toolpaths
    );
    assert_eq!(
        model.kind_of("module_frames_frame"),
        crate::pages::Page::Design
    );

    assert_eq!(
        crate::tool_names::name_of(&registry, "module_frames_frame"),
        "frame tool"
    );
    assert_eq!(
        crate::gui::english_about("module_frames_frame"),
        Some("Does frame to the selection")
    );
    assert!(icon_files().contains(&(
        "modules/frames/frame.png".into(),
        dir.join("frames/frame.png")
    )));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_tool_in_a_group_that_is_not_there_goes_first_and_says_so() {
    let dir = addons_with(
        "lost",
        &[("lost", true, &tool("odd", "design", "No Such Group", None))],
    );
    let mut toolbar = Toolbar::new();
    let first = toolbar.groups[0].name;
    let loaded = load(&mut Registry::default(), &mut toolbar, &from_addons(&dir));
    assert!(toolbar.groups[0].tools.contains(&"module_lost_odd"));
    assert_eq!(loaded.problems.len(), 1);
    assert!(
        loaded.problems[0].contains(&format!(
            "\"No Such Group\", so module_lost_odd is in {first}"
        )),
        "{:?}",
        loaded.problems
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn an_unsigned_or_broken_module_is_left_out_saying_why() {
    let dir = addons_with(
        "left-out",
        &[
            (
                "stranger",
                false,
                &tool("x", "design", "Create Vectors", None),
            ),
            ("broken", true, "[[tool]]\nid = \"Bad Id\""),
        ],
    );
    let mut registry = Registry::default();
    let mut toolbar = Toolbar::new();
    let loaded = load(&mut registry, &mut toolbar, &from_addons(&dir));
    assert!(loaded.modules.is_empty());
    assert!(registry.get("module_stranger_x").is_none());
    assert_eq!(loaded.problems.len(), 2, "{:?}", loaded.problems);
    assert!(loaded.problems[0].starts_with("The broken name module:"));
    assert!(loaded.problems[1].contains("not signed"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_modules_words_and_help_pages_join_powerwhittles_own() {
    let dir = addons_with(
        "worded",
        &[(
            "worded",
            true,
            &tool("frame", "design", "Create Vectors", None),
        )],
    );
    let folder = dir.join("worded");
    std::fs::create_dir_all(folder.join("words")).unwrap();
    std::fs::write(
        folder.join("words/en.ftl"),
        "tools-module-worded-frame = Frame Around\n",
    )
    .unwrap();
    std::fs::create_dir_all(folder.join("help/pictures/frame")).unwrap();
    std::fs::write(
        folder.join("help/frame.md"),
        "---\nreviewed: 2026-12-03\nsee-also: addons\n---\n\nDraws a frame.\n\n\
         ![Step 1](pictures/frame/step-1.png)\n",
    )
    .unwrap();
    std::fs::write(folder.join("help/pictures/frame/step-1.png"), [7, 8, 9]).unwrap();

    let mut registry = Registry::default();
    let loaded = load(&mut registry, &mut Toolbar::new(), &from_addons(&dir));
    assert!(loaded.problems.is_empty(), "{:?}", loaded.problems);

    assert_eq!(
        crate::tool_names::name_of(&registry, "module_worded_frame"),
        "Frame Around",
        "its own words name it, over the name in module.toml"
    );
    let page = powerwhittle_help::page("module_worded_frame").expect("its help page");
    assert!(
        page.body
            .contains("](pictures/modules/worded/frame/step-1.png)")
    );
    assert_eq!(
        powerwhittle_help::picture("modules/worded/frame/step-1.png"),
        Some(&[7u8, 8, 9][..])
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn what_is_typed_in_options_modules_reaches_the_modules_tools() {
    let setting = "[[setting]]\nkey = \"api_key\"\nname = \"API key\"\nsecret = true\n";
    let dir = addons_with(
        "set",
        &[(
            "keyed",
            true,
            &format!(
                "{}{setting}",
                tool("draw", "design", "Create Vectors", None)
            ),
        )],
    );
    let loaded = load(
        &mut Registry::default(),
        &mut Toolbar::new(),
        &from_addons(&dir),
    );
    assert!(loaded.problems.is_empty(), "{:?}", loaded.problems);
    let asked = with_settings();
    let keyed = asked.iter().find(|a| a.id == "keyed").unwrap();
    assert_eq!(keyed.name, "keyed name");
    assert_eq!(keyed.settings[0].name, "API key");
    assert!(keyed.settings[0].secret);

    let mut options = crate::options::Options::default();
    options.modules.set("keyed", "api_key", true, "abc");
    options
        .modules
        .set("someone-else", "api_key", true, "not yours");
    options.apply();
    let handed = loaded.modules[0].settings.read().unwrap().clone();
    assert_eq!(
        handed,
        serde_json::json!({ "api_key": "abc" })
            .as_object()
            .unwrap()
            .clone()
    );

    // taken out again, it is gone from the next run too
    options.modules.set("keyed", "api_key", true, "");
    options.apply();
    assert!(loaded.modules[0].settings.read().unwrap().is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_module_brings_its_pictures_3d_icons_tips_and_shortcuts_with_it() {
    let tools = [
        tool("frame", "design", "Create Vectors", None).replace(
            "form = \"create\"\n",
            "form = \"create\"\nshortcut = \"Ctrl+Alt+Shift+F9\"\n",
        ),
        tool("bore", "toolpaths", "Holes", None).replace(
            "form = \"create\"\n",
            "form = \"create\"\nshortcut = \"Ctrl+Alt+Shift+F9\"\n",
        ),
        "[[tip]]\ntext = \"**Frame** draws round anything.\"\ntool = \"frame\"\n\
         [[tip]]\ntext = \"Bore holes too.\"\ntool = \"bore\"\npicture = \"tips/bore.svg\"\n"
            .to_owned(),
    ]
    .concat();
    let dir = addons_with("whole", &[("whole", true, &tools)]);
    let folder = dir.join("whole");
    for file in [
        "frame.png",
        "pictures/gap.svg",
        "tips/bore.svg",
        "themes/3d/frame.png",
    ] {
        let path = folder.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "picture").unwrap();
    }
    std::fs::create_dir_all(folder.join("help/pictures")).unwrap();
    std::fs::write(folder.join("help/pictures/step.png"), "picture").unwrap();

    let mut registry = Registry::default();
    let loaded = load(&mut registry, &mut Toolbar::new(), &from_addons(&dir));

    // every picture it brings is found by its key: icons, form and tip pictures alike
    let pictures = icon_files();
    for key in ["frame.png", "pictures/gap.svg", "tips/bore.svg"] {
        let key = format!("modules/whole/{key}");
        assert!(pictures.iter().any(|(k, _)| *k == key), "{key}");
    }
    assert!(
        !pictures
            .iter()
            .any(|(k, _)| k.contains("whole/help/") || k.contains("whole/themes/")),
        "help and theme pictures are found where they belong"
    );
    assert_eq!(
        themed_files("icons-3d/3d"),
        [(
            "modules/whole/frame.png".to_owned(),
            folder.join("themes/3d/frame.png")
        )]
    );
    assert_eq!(themed_files("icons-3d/3d-angled"), []);

    // the first takes the key it asks for; the second finds it taken and says so
    let shortcut = |id: &str| registry.get(id).unwrap().meta().shortcut;
    assert_eq!(shortcut("module_whole_frame"), "Ctrl+Alt+Shift+F9");
    assert_eq!(shortcut("module_whole_bore"), "");
    assert!(
        loaded
            .problems
            .iter()
            .any(|p| p.contains("module_whole_bore has no shortcut")
                && p.contains("module_whole_frame's")),
        "{:?}",
        loaded.problems
    );

    let tips: Vec<Tip> = tips()
        .into_iter()
        .filter(|t| t.topic.starts_with("module_whole_"))
        .collect();
    assert_eq!(
        tips,
        [
            Tip {
                text: "**Frame** draws round anything.",
                picture: TipPicture::Tool("module_whole_frame"),
                topic: "module_whole_frame",
                toolpaths: false,
            },
            Tip {
                text: "Bore holes too.",
                picture: TipPicture::Scene("modules/whole/tips/bore.svg"),
                topic: "module_whole_bore",
                toolpaths: true,
            },
        ]
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_shortcut_a_built_in_action_has_stays_with_it() {
    let tools = tool("frame", "design", "Create Vectors", None).replace(
        "form = \"create\"\n",
        "form = \"create\"\nshortcut = \"F4\"\n",
    );
    let dir = addons_with("taken", &[("taken", true, &tools)]);
    let mut registry = Registry::default();
    let loaded = load(&mut registry, &mut Toolbar::new(), &from_addons(&dir));
    assert_eq!(
        registry.get("module_taken_frame").unwrap().meta().shortcut,
        ""
    );
    assert!(
        loaded.problems[0].contains("F4 is snap_options's"),
        "{:?}",
        loaded.problems
    );
    let _ = std::fs::remove_dir_all(dir);
}
