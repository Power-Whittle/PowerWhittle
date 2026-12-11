//! Backing up the settings: Help ▸ Back Up Settings, the backup made before the window layout
//! changes, and Options ▸ Backups' list.

use super::*;

/// A settings folder of its own for one test, with something in it to back up.
fn settings_folder(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "cut-craft-app-backups-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("words.txt"), "Whittle\n").unwrap();
    dir
}

#[test]
fn back_up_settings_lists_every_part_ticked_and_cancel_closes_it() {
    let mut h = Harness::at_start();
    h.choose_on_menu_bar("Help", &["Back Up Settings…"]);
    h.frame(vec![]);
    h.frame(vec![]);
    for part in powerwhittle_backup::Part::ALL {
        let name = powerwhittle_i18n::tr(part.key());
        assert!(h.text_at(&name).is_some(), "{name}: {:?}", h.texts());
    }
    assert!(
        h.text_at("Include the Web API access token and module keys")
            .is_some()
    );
    assert!(h.text_at("Save Backup…").is_some());
    let cancel = h.text_at("Cancel").unwrap();
    h.click(cancel, Modifiers::NONE);
    h.frame(vec![]);
    h.frame(vec![]);
    assert!(h.text_at("Save Backup…").is_none(), "closed");
}

#[test]
fn changing_the_window_layout_backs_up_first_and_options_lists_it() {
    let dir = settings_folder("layout");
    let mut h = Harness::new();
    h.given_config_folder(dir.clone());
    let auto = h.automatic_backups().unwrap();
    let other = if h.options().general.layout == crate::options::WindowLayout::Canvas {
        "layout_ribbon"
    } else {
        "layout_canvas"
    };
    h.set_layout(other);
    let kept = auto.kept();
    assert_eq!(kept.len(), 1);
    assert_eq!(
        kept[0].manifest.reason,
        powerwhittle_backup::Reason::BeforeLayoutChange
    );
    // picking the layout already in use changes nothing, so backs up nothing
    h.set_layout(other);
    assert_eq!(auto.kept().len(), 1);

    h.open_options_at("backups");
    h.frame(vec![]);
    h.frame(vec![]);
    assert!(
        h.text_at("Before changing the window layout").is_some(),
        "{:?}",
        h.texts()
    );
    assert!(h.text_at("Back up every week").is_some());
    assert!(h.text_at("Backups to keep").is_some());
}

#[test]
fn tests_back_up_nothing_unless_they_say_where() {
    let h = Harness::new();
    assert!(h.automatic_backups().is_none());
}

#[test]
fn help_has_restore_settings() {
    let h = Harness::new();
    assert!(
        h.menu_items("Help")
            .iter()
            .any(|item| item.action == "restore_settings"),
        "Help ▸ Restore Settings…"
    );
}

#[test]
fn restoring_from_options_shows_each_part_backs_up_first_then_restores_and_reloads() {
    let dir = settings_folder("restore");
    let mut h = Harness::new();
    h.given_config_folder(dir.clone());
    h.given_tools_path(dir.join("tools.json"));
    h.given_bits(|db| db.tools[0].name = "Kept Bit".into());
    h.tools_changed("saved");
    let auto = h.automatic_backups().unwrap();
    auto.make(powerwhittle_backup::Reason::Weekly, 1)
        .unwrap()
        .unwrap();
    // changed since the backup
    std::fs::write(dir.join("words.txt"), "Changed\n").unwrap();
    h.given_bits(|db| db.tools[0].name = "New Bit".into());
    h.tools_changed("saved");

    h.open_options_at("backups");
    h.frame(vec![]);
    h.frame(vec![]);
    let restore = h
        .text_at("Restore…")
        .expect("a Restore… button by the backup");
    h.click(restore, Modifiers::NONE);
    h.frame(vec![]);
    h.frame(vec![]);
    assert!(h.restoring(), "the preview opened");
    for words in [
        "Spelling words",
        "Bit Library",
        "In the backup",
        "Here now",
        "Skip",
        "Merge",
        "Replace",
        "Restore",
    ] {
        assert!(h.text_at(words).is_some(), "{words}: {:?}", h.texts());
    }
    h.restore_way(
        powerwhittle_backup::Part::Words,
        powerwhittle_backup::Way::Replace,
    );
    h.frame(vec![]);
    let restore = h.text_at("Restore").unwrap();
    h.click(restore, Modifiers::NONE);
    h.frame(vec![]);
    h.frame(vec![]);

    assert!(!h.restoring(), "closed");
    assert_eq!(
        std::fs::read_to_string(dir.join("words.txt")).unwrap(),
        "Whittle\n"
    );
    // the Bit Library merged: the bit added since is kept, the one in the backup is back,
    // and the app uses them straight away
    assert!(h.has_bit("Kept Bit") && h.has_bit("New Bit"));
    let before = auto
        .kept()
        .into_iter()
        .find(|k| k.manifest.reason == powerwhittle_backup::Reason::BeforeRestore)
        .expect("a backup of how things were, made first");
    let undo = powerwhittle_backup::open(&before.path).unwrap();
    let undone = undo.preview(&dir);
    let words = undone
        .iter()
        .find(|l| l.part == powerwhittle_backup::Part::Words)
        .unwrap();
    assert_eq!(
        words.not_here, 1,
        "the backup made first has the changed words"
    );
    assert!(
        h.status_message().contains("Restored"),
        "{}",
        h.status_message()
    );
}

#[test]
fn restoring_settings_uses_them_straight_away() {
    let dir = settings_folder("restore-settings");
    let mut h = Harness::new();
    h.given_config_folder(dir.clone());
    let was = h.options().general.layout;
    h.options().save_to(&dir.join("options.json")).unwrap();
    let auto = h.automatic_backups().unwrap();
    let backup = auto
        .make(powerwhittle_backup::Reason::Weekly, 1)
        .unwrap()
        .unwrap();
    let other = if was == crate::options::WindowLayout::Canvas {
        "layout_ribbon"
    } else {
        "layout_canvas"
    };
    h.set_layout(other);
    h.options().save_to(&dir.join("options.json")).unwrap();
    assert_ne!(h.options().general.layout, was);

    h.restore_from(&backup);
    h.restore_way(
        powerwhittle_backup::Part::Settings,
        powerwhittle_backup::Way::Replace,
    );
    h.frame(vec![]);
    h.frame(vec![]);
    let restore = h.text_at("Restore").unwrap();
    h.click(restore, Modifiers::NONE);
    h.frame(vec![]);
    assert_eq!(h.options().general.layout, was);
}

#[test]
fn a_damaged_backup_is_refused_with_a_message_and_changes_nothing() {
    let dir = settings_folder("restore-damaged");
    let bad = dir.join("bad.ccbackup");
    std::fs::write(&bad, "not a zip").unwrap();
    let mut h = Harness::new();
    h.given_config_folder(dir.clone());
    h.restore_from(&bad);
    h.frame(vec![]);
    assert!(!h.restoring());
    assert!(
        h.status_message().contains("not a PowerWhittle backup"),
        "{}",
        h.status_message()
    );
    assert!(
        h.automatic_backups().unwrap().kept().is_empty(),
        "no backup made"
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("words.txt")).unwrap(),
        "Whittle\n"
    );
}
