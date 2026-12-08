//! The name a copy of PowerWhittle shows people. Releases are numbered 1, 2, 3 and so on, with
//! no dots: "Release 1". Inside, Cargo needs a semver version, so Release N is stored as
//! `N.0.0` and only the first number ever changes. From Release 3 the git tag is `release-N`
//! (Release 1 and 2 were `v1.0.0` and `v2.0.0`), and the download file names carry the same
//! `release-N` (`scripts/release-tag`), so no dotted number shows anywhere people look.
//!
//! A copy that is not a release is named for the release it is heading toward: the nightly is
//! "Release 2 - Nightly a1b2" and a copy built by hand "Release 2 - Test build a1b2", where
//! `a1b2` starts the commit it was built from. Bug reports and job files keep the full semver
//! version and commit; this name is only for people to read.

use powerwhittle_i18n::tr;

/// How many characters of the commit a nightly or test build shows.
/// Four: the release number already tells builds of different releases apart, so the commit
/// only has to differ among one release's nightlies.
pub const SHORT_COMMIT: usize = 4;

/// What kind of copy this is, and so what it is called.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuildName {
    /// A published release: "Release 1".
    Release(u64),
    /// A release from before release numbers, by its old version: "Version 0.7.10".
    Version(String),
    /// The rolling nightly, heading toward release `next`: "Release 2 - Nightly a1b2".
    Nightly { next: u64, commit: Option<String> },
    /// Built by hand, heading toward release `next`: "Release 2 - Test build a1b2".
    Test { next: u64, commit: Option<String> },
}

/// The release number a semver version stands for: `1.0.0` is Release 1. Anything else
/// (`0.7.10`, `1.2.0`, `1.0.0-beta`) is not a numbered release.
pub fn release_number(version: &str) -> Option<u64> {
    let mut parts = version.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let rest: Vec<&str> = parts.collect();
    (major >= 1 && rest == ["0", "0"]).then_some(major)
}

/// The semver version Release `number` is stored as: Release 1 is `1.0.0`.
pub fn version_of_release(number: u64) -> String {
    format!("{number}.0.0")
}

/// The release a copy at `version` is heading toward: the one after its release, or Release 1
/// from any version before release numbers.
pub fn next_release(version: &str) -> u64 {
    let major = version
        .split('.')
        .next()
        .and_then(|m| m.parse::<u64>().ok())
        .unwrap_or(0);
    major + 1
}

impl BuildName {
    /// The name of a published release at `version`, such as one the updater found.
    pub fn of_version(version: &str) -> Self {
        release_number(version).map_or_else(|| Self::Version(version.to_owned()), Self::Release)
    }

    /// The name of a copy at `version`, of build `kind` (`release`, `nightly`, or none for a
    /// copy built by hand), from `commit`.
    pub fn of_build(version: &str, kind: Option<&str>, commit: Option<&str>) -> Self {
        let next = next_release(version);
        let commit = commit
            .filter(|c| !c.is_empty())
            .map(|c| c.chars().take(SHORT_COMMIT).collect());
        match kind {
            Some("release") => Self::of_version(version),
            Some("nightly") => Self::Nightly { next, commit },
            _ => Self::Test { next, commit },
        }
    }

    /// This copy's name.
    pub fn this() -> Self {
        Self::of_build(
            env!("CARGO_PKG_VERSION"),
            option_env!("POWERWHITTLE_BUILD_KIND"),
            option_env!("POWERWHITTLE_BUILD_COMMIT"),
        )
    }

    /// The name in the language in use.
    pub fn text(&self) -> String {
        match self {
            Self::Release(n) => tr!("build-release", number = n.to_string()),
            Self::Version(v) => tr!("build-version", version = v.clone()),
            Self::Nightly { next, commit } => commit.as_ref().map_or_else(
                || tr!("build-nightly", number = next.to_string()),
                |c| {
                    tr!(
                        "build-nightly-commit",
                        number = next.to_string(),
                        commit = c.clone()
                    )
                },
            ),
            Self::Test { next, commit } => commit.as_ref().map_or_else(
                || tr!("build-test", number = next.to_string()),
                |c| {
                    tr!(
                        "build-test-commit",
                        number = next.to_string(),
                        commit = c.clone()
                    )
                },
            ),
        }
    }
}

/// This copy's name in the language in use: "Release 1", "Release 2 - Nightly a1b2".
pub fn this_name() -> String {
    BuildName::this().text()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_n_is_stored_as_n_0_0() {
        assert_eq!(release_number("1.0.0"), Some(1));
        assert_eq!(release_number("2.0.0"), Some(2));
        assert_eq!(release_number("12.0.0"), Some(12));
        assert_eq!(version_of_release(3), "3.0.0");
        assert_eq!(release_number(&version_of_release(7)), Some(7));
    }

    #[test]
    fn dotted_versions_are_not_release_numbers() {
        assert_eq!(release_number("0.7.10"), None);
        assert_eq!(release_number("1.2.0"), None);
        assert_eq!(release_number("1.0.1"), None);
        assert_eq!(release_number("1.0.0-beta.1"), None);
        assert_eq!(release_number("0.0.0"), None);
        assert_eq!(release_number("nightly"), None);
    }

    #[test]
    fn a_release_is_named_by_its_number() {
        assert_eq!(
            BuildName::of_build("1.0.0", Some("release"), Some("c672203")),
            BuildName::Release(1)
        );
        assert_eq!(BuildName::Release(1).text(), "Release 1");
        assert_eq!(BuildName::of_version("2.0.0").text(), "Release 2");
    }

    #[test]
    fn an_old_release_keeps_its_version() {
        assert_eq!(BuildName::of_version("0.7.10").text(), "Version 0.7.10");
    }

    #[test]
    fn a_nightly_is_named_for_the_release_it_heads_toward() {
        // before Release 1, every nightly heads toward it
        let before = BuildName::of_build("0.7.10", Some("nightly"), Some("c672203abcde"));
        assert_eq!(before.text(), "Release 1 - Nightly c672");
        // after Release 1 it heads toward Release 2, so it never looks older than what is out
        let after = BuildName::of_build("1.0.0", Some("nightly"), Some("a1b24"));
        assert_eq!(after.text(), "Release 2 - Nightly a1b2");
    }

    #[test]
    fn a_copy_built_by_hand_is_a_test_build() {
        assert_eq!(
            BuildName::of_build("1.0.0", None, Some("a1b24")).text(),
            "Release 2 - Test build a1b2"
        );
        assert_eq!(
            BuildName::of_build("1.0.0", None, None).text(),
            "Release 2 - Test build"
        );
        assert_eq!(
            BuildName::of_build("1.0.0", Some("nightly"), Some("")).text(),
            "Release 2 - Nightly"
        );
    }

    #[test]
    fn this_copy_has_a_name() {
        assert!(this_name().starts_with("Release "), "{}", this_name());
    }
}
