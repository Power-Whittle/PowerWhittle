# The name a copy of PowerWhittle shows (Help ▸ About, the title bar, the status bar).
# Releases are numbered 1, 2, 3 with no dots. $number is the release number.
build-release = Release { $number }
# A release from before release numbers, such as 0.7.10.
build-version = Version { $version }
# The rolling nightly test release, named for the release it is heading toward. $commit is
# the first few characters of the commit it was built from.
build-nightly = Release { $number } - Nightly
build-nightly-commit = Release { $number } - Nightly { $commit }
# A copy built from the source code by hand.
build-test = Release { $number } - Test build
build-test-commit = Release { $number } - Test build { $commit }
