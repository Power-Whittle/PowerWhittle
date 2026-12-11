# Updating, building and releasing PowerWhittle

Every command below is run from the repository's root folder, the one with `Cargo.toml` in it:

```bash
cd ~/cut-craft   # or wherever you cloned it
```

## One-time setup

Do this once on a new machine or a fresh clone.

1. Install Rust (rustup; it fetches the version `rust-toolchain.toml` names on first use), then the test runner the commit hook uses:

   ```bash
   cargo install cargo-nextest --locked
   ```

   Lua gadgets compile Lua from C, so a C compiler is needed too: on Windows, Visual Studio
   Build Tools with "Desktop development with C++"; on Linux, `gcc` or `clang` (usually there
   already, e.g. `sudo apt install build-essential`).

2. Turn on the commit hook. It runs `cargo fmt --check`, `cargo clippy` with every warning as
   an error, and the whole test suite before each commit:

   ```bash
   git config core.hooksPath .githooks
   ```

3. Check the two remotes. `origin` is GitHub and `gitea` is the Gitea server:

   ```bash
   git remote -v
   ```

   You should see these two push lines:

   ```text
   gitea   https://git.yax.family/matthew/cut-craft.git (push)
   origin  git@github.com:Power-Whittle/PowerWhittle.git (push)
   ```

   The repository moved from `NoobyNull/Cut-Craft` to `Power-Whittle/PowerWhittle`; GitHub
   forwards the old address, so a clone that still uses it works.

   If `gitea` is missing, add it:

   ```bash
   git remote add gitea https://git.yax.family/matthew/cut-craft.git
   ```

## Get the latest code

1. Make sure you are on `main` with nothing uncommitted:

   ```bash
   git switch main
   git status --short
   ```

   `git status --short` should print nothing. If it lists files, commit them (see the next
   section) or set them aside before you go on.

2. Pull the latest `main` from GitHub:

   ```bash
   git pull --ff-only origin main
   ```

   If this stops with "Not possible to fast-forward", someone else pushed while you had local
   commits. Run `git pull --rebase origin main`, fix any conflicts it reports, and then
   continue.

## Commit and push a change

1. See what changed:

   ```bash
   git status --short
   git diff
   ```

2. Stage the files you mean to commit. Name them; do not stage everything blindly:

   ```bash
   git add path/to/file another/file
   ```

3. Commit. The hook runs the full gate first, which takes a minute or two. If it fails, the
   commit is not made: fix what it reports, `git add` again, and commit again.

   ```bash
   git commit -m "Area: what changed, in one line"
   ```

   Add a line `Fixes #123` to the message to close GitHub issue 123 when the commit reaches
   GitHub.

4. Push `main` to both remotes:

   ```bash
   git push origin main
   git push gitea main
   ```

   A push to `main` on GitHub starts **CI** (Linux, Windows and macOS tests), **Release**,
   which rebuilds the rolling `nightly` pre-release for Linux and Windows, and **Release tag**,
   which tags and releases `main`'s version if it has no tag yet.

## Build and run locally

1. Build the release binary:

   ```bash
   cargo build --release -p powerwhittle
   ```

   The first build takes several minutes; later ones take about three. The program is
   `target/release/powerwhittle`.

2. Run it:

   ```bash
   cargo run --release -p powerwhittle
   ```

3. To run the same checks the commit hook runs, without committing:

   ```bash
   .githooks/pre-commit
   ```

## Capture a tutorial video's frames

```bash
cargo run -p powerwhittle -- --tutorial-capture overview some-folder
```

The app plays the tutorial called `overview`, one scene for each spoken line, and quits. It
saves each scene as `some-folder/frames/NN-<beat>.png` (the whole window, nothing drawn on it)
and writes `some-folder/timeline.json`: the window's size in pixels, and where in each frame the
thing its line is about is. The tutorials are in `crates/app/src/tutorials/`; a test plays each
one and fails when a line's button has moved out of sight or been renamed.

Frames are 3840 x 2160, or 2560 x 1440 when the screen has no room for that; the timeline says
which. Leave the mouse alone while it runs, as the app still listens to it. On Linux with
KWin installed, a virtual screen gives the full size and keeps your own mouse out of it:

```bash
dbus-run-session -- kwin_wayland --virtual --width 3840 --height 2160 --no-lockscreen \
  --no-global-shortcuts --socket wayland-tutorials --xwayland --exit-with-session \
  "target/debug/powerwhittle --tutorial-capture overview some-folder"
```

## Cut a versioned release

The version only changes when you decide to release, and then by one step. Merging pull
requests never changes it; between releases the rolling `nightly` pre-release carries the
newest code.

- **patch** (the usual release): 0.6.0 → 0.6.1 → 0.6.2
- **minor** (a milestone): 0.6.2 → 0.7.0

Whenever `main`'s version has no tag yet, **Release tag** makes it: it tags the commit the
version arrived in and starts the three **Builds** workflows on that tag, one per computer
(Linux, Windows, macOS). Each builds, start-checks and runs its own tests (format, Clippy,
every test, on the tagged code), and only once those pass signs its own files and adds them
to the release: whichever finishes first publishes it, and the others add to it as they
finish, so one that fails or waits for a runner holds back none of the others. A computer
that finishes after a newer release is already out adds nothing to the older one: that
version is skipped for it, and it ships with the newer one. So Linux, Windows and macOS can
each be on a different version for a while. Nobody pushes tags by hand, and a release tag is never moved or deleted (see
"Repository protection").

Afterwards, `git pull` and push `main` and the new tag to the Gitea mirror too
(`git push gitea main --tags`), since the bots push only to GitHub.

**Release day** (`.github/workflows/weekly-release.yml`) does all of this by itself every
Thursday at 07:00 Pacific: when anything users run changed since the last release, it opens the
`chore: release N` pull request with a what's-new drafted from the pull request titles
(`scripts/release-whats-new`), and auto-merge takes it from there. It doesn't retake the README
pictures. A merge to `main` only runs CI; the nightly is built each night (or from Actions →
Release → Run workflow). By hand, to cut a release:

1. Get the latest code and make sure the gate passes (see above), with `git status --short`
   printing nothing. Run `git fetch --tags` so the last release's tag is there.

2. Move to the next release. Releases are numbered 1, 2, 3 with no dots, and that number is
   all people see ("Release 2"). Cargo needs a semver version inside, so Release N is stored
   as `N.0.0`; only the first number ever moves. The release is tagged `release-N`, and its
   download files are named the same way (`powerwhittle-release-3-windows-x86_64.zip`), so
   no dotted number shows on the Releases page (`scripts/release-tag`; Release 1 and 2 were
   tagged `v1.0.0` and `v2.0.0`). Copies on 0.x, and Release 1 and 2, only look for `v`
   tags, so they are not offered Release 3 or later: their users download it by hand.

   ```bash
   scripts/release-version          # 2.0.0 -> 3.0.0: Release 2 -> Release 3
   ```

   A copy that is not a release names itself after the release it is heading toward, with the
   start of its commit: the nightly is "Release 2 - Nightly a1b2" and a copy built by hand
   "Release 2 - Test build a1b2" (`crates/build-name`; the Builds and nightly workflows set
   `POWERWHITTLE_BUILD_KIND`).

   It updates `Cargo.toml` and `Cargo.lock`, and prints the pull requests merged since the last
   release, sorted into New and Fixed by their titles. It refuses if the current version was
   never released, since a release pull request is then already waiting.

3. Replace the bullets in `crates/app/whats-new.md` with this release's changes, using that
   list. The start page shows them under "What's new". Keep it to about four short lines, or
   the start page's links no longer fit and a test fails.

4. Take the README's pictures again, but only when `scripts/release-version` says they are
   out of date (something the app shows changed since they were last taken). When it says
   they still match, skip this step:

   ```bash
   cargo run --release -p powerwhittle -- --screenshots docs/screenshots
   ```

   The app opens, sets up each scene, saves it as `docs/screenshots/NN-name.png` and quits
   (about half a minute). It needs a display: on a Linux machine without one, run it under
   `xvfb-run -a` (packages `xvfb`, `libxkbcommon-x11-0` and `mesa-vulkan-drivers`). Look over
   the pictures before committing them; a picture the README doesn't use can be left out.
   A scene named `…-dark` is the one before it again in the dark theme, and is also saved
   as `NN-…-light-and-dark.png`, the two side by side: the README shows those for the
   window layouts.

5. `main` is protected, so the version goes in through a pull request like any other change.
   Commit the files on a branch and open a pull request titled `chore: release 2`:

   ```bash
   git switch -c cut-release-2   # not release-2: that is the release's tag
   git add Cargo.toml Cargo.lock crates/app/whats-new.md docs/screenshots  # if retaken
   git commit -m "Release 2"
   git push -u origin cut-release-2
   gh pr create --title "chore: release 2" --body "Release 2"
   ```

6. When CI is green, merge it. **Release tag** tags release-2 on the merge and starts
   **Builds (Linux)** (`.tar.gz`, AppImage, Flatpak, `.deb`, `.rpm`), **Builds (Windows)**
   (`.zip`) and **Builds (macOS)** (DMG). Each signs its files and adds them to the release on
   GitHub's Releases page, titled "PowerWhittle Release 2", as soon as it is done. Watch with `gh run list --limit 6`.

   Installed copies are offered the new version only once their own computer's signed file is
   on the release: the updater asks GitHub for its latest release and compares release
   numbers (any 0.x version counts as Release -1, older than every release), so a release
   that has Linux's files but not yet Windows's leaves Windows copies told they are up to date
   until Windows's arrive.

7. Build the same version locally (see "Build and run locally").

## Repository protection

Two rulesets (Settings → Rules → Rulesets) guard the GitHub repository:

- **Protect main**: `main` can't be deleted or force-pushed, and changes reach it only through
  pull requests whose CI (`check (ubuntu-latest)`, `check (windows-latest)`) and title check
  (`kind`) pass. CI also runs `check (macos-latest)`, which is not required: it reports, and
  a Mac-only failure doesn't hold back a merge. No review is required. Nobody bypasses it, admins included, except deploy
  keys (none is set up, and nothing needs one). To override in an emergency, set the ruleset
  to Disabled and back to Active afterwards.
- **Protect release tags**: a `release-*` or `v*` tag can't be deleted or moved once it exists. New tags can
  still be made, which is how **Release tag** makes them with the workflow's own token. Keep
  "Restrict creations" off in this ruleset, or Release tag can't tag.

## When something goes wrong

- **The hook fails on formatting.** Run `cargo fmt --all`, `git add` the files again and
  commit again.
- **The hook fails on clippy.** Fix what it names. "Function has too many lines" means the
  function is over 100 lines: move a part of it into a function of its own.
- **A push is refused with "fetch first".** Someone pushed first. Run
  `git pull --rebase origin main`, then push again.
- **GitHub says "This repository moved".** Point `origin` at the new address:
  `git remote set-url origin git@github.com:Power-Whittle/PowerWhittle.git`.
- **A release came out wrong.** Its tag can't be moved or deleted. Fix it on `main` and cut the
  next release (`scripts/release-version`, above).
- **A version merged but no release appeared.** Open Actions → **Release tag** and read the run
  for that merge; **Run workflow** there tries again. If the tag exists but one computer's
  build failed (or GitHub never started it), open Actions → that **Builds (…)** workflow →
  **Run workflow**, leave "Use workflow from" on `main`, and type the tag (such as `v0.5.3`)
  in the box. It adds that computer's files to the release, or publishes the release if no
  other computer's build has yet. The others are not touched.
