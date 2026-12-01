//! PowerWhittle's environment variables, read under their `POWERWHITTLE_` names, or under the
//! names they had when the app was called CutCraft (`CUT_CRAFT_` and `CUTCRAFT_`), so a setup
//! made before the rename keeps working.

use std::ffi::OsString;

/// The prefix every PowerWhittle variable's name starts with.
pub const PREFIX: &str = "POWERWHITTLE_";
/// The prefixes the same variables had before the rename, tried in this order.
pub const OLD_PREFIXES: [&str; 2] = ["CUT_CRAFT_", "CUTCRAFT_"];

/// Every name `name` (a `POWERWHITTLE_` name) is read under, the new one first.
pub fn names(name: &str) -> Vec<String> {
    let mut all = vec![name.to_owned()];
    if let Some(rest) = name.strip_prefix(PREFIX) {
        all.extend(OLD_PREFIXES.iter().map(|old| format!("{old}{rest}")));
    }
    all
}

/// The first of `name`'s [`names`] that `get` finds set and not empty.
pub fn lookup(name: &str, get: impl Fn(&str) -> Option<OsString>) -> Option<OsString> {
    names(name)
        .iter()
        .filter_map(|n| get(n))
        .find(|value| !value.is_empty())
}

/// The variable `name` (a `POWERWHITTLE_` name) from this process's environment, under its
/// new name or, failing that, its old one.
pub fn var_os(name: &str) -> Option<OsString> {
    lookup(name, |n| std::env::var_os(n))
}

/// As [`var_os`], as text; a value that is not valid text counts as unset.
pub fn var(name: &str) -> Option<String> {
    var_os(name).and_then(|v| v.into_string().ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn environment(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
        let map: HashMap<String, OsString> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), OsString::from(v)))
            .collect();
        move |name| map.get(name).cloned()
    }

    #[test]
    fn the_new_name_is_read() {
        let get = environment(&[("POWERWHITTLE_ICON_DIR", "/new")]);
        assert_eq!(lookup("POWERWHITTLE_ICON_DIR", get), Some("/new".into()));
    }

    #[test]
    fn both_old_spellings_still_work() {
        let get = environment(&[("CUT_CRAFT_ICON_DIR", "/old")]);
        assert_eq!(lookup("POWERWHITTLE_ICON_DIR", get), Some("/old".into()));
        let get = environment(&[("CUTCRAFT_BUG_URL", "http://old")]);
        assert_eq!(
            lookup("POWERWHITTLE_BUG_URL", get),
            Some("http://old".into())
        );
    }

    #[test]
    fn the_new_name_wins_over_an_old_one() {
        let get = environment(&[
            ("CUT_CRAFT_ICON_DIR", "/old"),
            ("CUTCRAFT_ICON_DIR", "/older"),
            ("POWERWHITTLE_ICON_DIR", "/new"),
        ]);
        assert_eq!(lookup("POWERWHITTLE_ICON_DIR", get), Some("/new".into()));
    }

    #[test]
    fn an_empty_value_counts_as_unset() {
        let get = environment(&[
            ("POWERWHITTLE_BUG_URL", ""),
            ("CUTCRAFT_BUG_URL", "http://old"),
        ]);
        assert_eq!(
            lookup("POWERWHITTLE_BUG_URL", get),
            Some("http://old".into())
        );
        let get = environment(&[("POWERWHITTLE_BUG_URL", "")]);
        assert_eq!(lookup("POWERWHITTLE_BUG_URL", get), None);
    }

    #[test]
    fn nothing_set_is_none() {
        assert_eq!(lookup("POWERWHITTLE_ICON_DIR", environment(&[])), None);
    }

    #[test]
    fn names_lists_the_new_name_then_the_old_ones() {
        assert_eq!(
            names("POWERWHITTLE_GOOGLE_API_KEY"),
            [
                "POWERWHITTLE_GOOGLE_API_KEY",
                "CUT_CRAFT_GOOGLE_API_KEY",
                "CUTCRAFT_GOOGLE_API_KEY"
            ]
        );
    }
}
