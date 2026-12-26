# Contributing

Work on a branch named for the area, keep `cargo fmt`, `cargo clippy` and `cargo nextest`
clean (`.githooks/pre-commit` runs all three), and open a pull request into `main`.
[BUILDING.md](BUILDING.md) has the setup.

## Help for every tool

Help lives in its own crate, `crates/help`: one Markdown page per tool at
`crates/help/pages/tools/<tool id>.md`, plus Contents, Design and Toolpaths. A page starts with
a header, then says in steps, with pictures where a beginner needs them, how to use the tool:

    ---
    reviewed: 2026-11-14
    see-also: profile_toolpath, vcarve_engrave_toolpath
    ---

`see-also` and every `help:` link in the words make the help's link graph: a tool's page lists
the pages it names **and** the pages that name it, so links work both ways from one list.
Every page names at least one related page (tests fail otherwise); they show in its side bar
under Related, with its tool group under Other tools like this. When people search with a word
the help doesn't use, add it to `crates/help/synonyms.txt`.

**The help rule.** At the end of every piece of work, go back and update the help for every
tool or setting you added or changed: its steps, pictures and settings, and links to the pages
around it. If the page truly needs no change, set its `reviewed:` line to today's date to
declare it checked. A pull request does not pass without this:

- `scripts/help-touched` (run by the **check** job on every pull request) fails when a command
  crate under `crates/commands/` changed and the page of each tool it makes did not, or when
  other program code changed and no help page did. Tests, `build.rs` and Cargo files are left
  out. Run it yourself before pushing: `scripts/help-touched origin/main`.
- The help crate's tests fail on a page whose header will not read, and the app's on a link to
  a page that does not exist or a command with no page.

Each tool also needs short help in the code: a tooltip (the crate's first `//!` sentence) that
says what it does, a help page intro (the `///` doc comment on its `Params`), and a `///`
doc comment on every setting and every option of a choice. The help coverage suite checks
this apart from the other tests:

    cargo nextest run -p powerwhittle --profile help

It fails only on gaps not listed in `crates/app/help/coverage-baseline.txt`. When you fix a
gap, delete its line there. The Help coverage workflow keeps one GitHub issue (label
`help-coverage`) listing every gap still open.

### Adding a help video

A help page or a Did You Know? tip gets a **▶ Watch** button by one line in `videos.json` at the
top of the repository, no release needed: installed copies read the file from `main` as they
start.

    "tip:hover_note": { "available": true, "video": "ecUECPzlHjQ", "minutes": 1 },
    "help:offset":    { "available": true, "video": "ONos5Y09qsk", "start": 30 }

1. Make the video **public** on YouTube first. A private or scheduled video gets
   `"available": false` (or no line) until it is public.
2. Find the place in `videos-places.txt`: `help:` and a help page, or `tip:` and a tip's id
   (the first word of each tip in `crates/app/src/app/tips/list.rs`). A tip's id never
   changes, even when the tip is reworded.
3. Add the line: `video` is the 11 characters after `watch?v=` (or after `/shorts/`).
   `start` skips to that second; `minutes` shows on a tip's button.
4. Set `updated` to today and open a pull request. The tests refuse a place the app doesn't
   have, an id that isn't one, and a file that won't read.

`videos-places.txt` is written by `cargo test -p powerwhittle --bin powerwhittle
write_video_places -- --ignored` (a test fails when it is out of date, after a help page or
tip is added). The **Help videos** workflow checks every Monday that each available video can
still be watched, and keeps one issue listing any that can't; it never edits `videos.json`.

## Logging

Log where something crosses a boundary, not on every line. A bug report is only as good as the
story in the log, so every new tool and job follows these rules:

- **Info:** what the user did (a click, a tool, a menu item) and the start and end of every job,
  with how it ended and how long it took. Use `logs::step` for actions and `logs::doing` for jobs.
- **Info, or Error if it failed:** anything that leaves the app: opening, saving, importing and
  exporting files, the updater, bug reports, the Web API, Google AI, and sending G-code to a
  machine. Say what it did and whether it worked.
- **Error:** every failure the user sees, with its cause.
- **Warn:** something went wrong but the app recovered, for example by falling back to a default.
- **Debug:** a job's stages and the settings it used.
- **Trace:** detail inside a calculation (passes, segments, intersections), only where it helps
  chase a bug.

Pure maths functions and per-frame drawing never log, even at Trace: they run thousands of times
a second, and the job around them already says what went in and what came out. Never log a secret;
register any new key or token with `logs::redact`.

To watch the log while you work, run `powerwhittle -n -v 3` (`-n` shows it in the terminal, `-v`
sets 0 Error, 1 Warn, 2 Info (the default), 3 Debug, 4 Debug with Trace for calculations, 5
Debug with Trace for calculations, tools and UI). `POWERWHITTLE_LOG` sets levels per area, such as
`info,toolpaths=trace`.

## Rotary tests

Rotary work (the turning axis, the rotary toolpaths, the posts that write A, and the
`powerwhittle-rotary` crate that knows where the material and the model are in space) has its own
suite. Run it after any change that touches rotary:

    cargo nextest run --workspace --profile rotary

## Words the app shows

Every word the app shows lives in a Fluent file under `crates/i18n/locales/en/`, one file per
area (`menus.ftl`, `forms.ftl`, `start.ftl`, ...), under a key. The code asks for the key,
never the words, so a language pack can swap them; English is built in and fills in any key a
pack has no words for yet.

    commit-calculate = Calculate
        .tooltip = Work out the toolpath with these settings
    start-whats-new = What's new in v{ $version }

    ui.button(tr!("commit-calculate")).on_hover_hint(tr!("commit-calculate.tooltip"));
    ui.strong(tr!("start-whats-new", version = env!("CARGO_PKG_VERSION")));

- Keys are lower-case words joined by hyphens, starting with their area (`menu-`, `form-`).
  A button's tooltip is an attribute of the same message (`.tooltip`), so they move together.
- A length or other measured number goes in already written in the job's units, by the code
  that writes the number box beside it. A count that picks a plural goes in as a number:
  `{ $count -> [one] { $count } toolpath *[other] { $count } toolpaths }`.
- Leave room: labels sit in fixed areas and never reflow, and other languages run up to 40%
  longer than English. `powerwhittle_i18n::pseudo()` is a test language that stretches every word
  by that much.

### Tools and bits

A **tool** is a button on the screen (Draw Circle, Pocket Toolpath, Find Tool). What goes in
the spindle is a **bit**: the Bit Library, Select Bit, a bit's diameter, bit changes, Bit
Number (the `T` in G-code, shown as `T1`, `T2`...). **Tool changer** keeps its name, as it is
the machine part's own, with "(ATC)" where it is named on its own. Other programs' file kinds
keep their names (a "Vectric tool database"). The test `cutters_are_called_bits_in_the_english_words`
(`crates/app/src/tool_names/bit_words.rs`) fails on the old cutter words in the English text,
the help pages and the text the code shows.

### American English

The English is American: center, color, gray, millimeter, catalog, molding, canceled,
labeled, modeling, organize, counterclockwise. The test `the_english_words_are_american`
(`crates/app/src/tool_names/american_words.rs`) fails on British spellings in the English
text, the help pages, the gadgets and the text the code shows. Names saved in people's files
keep their spelling (a setting's key, a tool's id such as `moulding_toolpath`, the Bit
Library's `Catalogues` group, the Materials Library's material names): renaming one needs a
migration. Find Tool and the help search still find a tool by its British spelling.

Languages have their own test suite, run by the **Languages** workflow:

    cargo nextest run -p powerwhittle -p powerwhittle-i18n --profile languages

The **hard-coded text** check in it (also in the ordinary run) warns of words handed
straight to a button, label, tooltip, menu, window or the status line in `crates/app/src`: a
warning on the pull request, never a fail. It does fail on a key with no English words. Text
already in the code before the move is listed in `crates/app/i18n/hard-coded-baseline.txt`;
when you move one into Fluent, delete its line (a stale line is warned of too, so the list
only shrinks).

A form's words (each setting's name, tooltip and choices, from the command's doc comments)
are copied into `crates/i18n/locales/en/settings.ftl`, keyed by their English words. When you
change a form, write that file again: `cargo test -p powerwhittle --bin powerwhittle
write_settings_words -- --ignored` (a test fails until you do).

## Lint checks

The Lint workflow (`.github/workflows/lint.yml`) runs four more checks on every pull request:

- **cargo-deny** (`deny.toml`): every library's license must suit PolyForm Noncommercial and a
  later MIT or Apache-2.0, every crate must come from crates.io, and no crate may have a RustSec
  security advisory. It also runs daily, since advisories appear without any change here. A
  new crate of ours needs `publish.workspace = true` and `license-file.workspace = true`. An
  advisory with no fix goes in `deny.toml`'s `ignore`, with its reason.
- **cargo-machete**: no crate lists a dependency it never uses.
- **typos** (`_typos.toml`): common misspellings. Add a real word it mistakes for a typo there.
- **actionlint**: mistakes in the workflow files and their shell scripts.

## Test suites by area

Every test belongs to exactly one suite, by area of the app: Core geometry, Toolpath
generation, 3D modeling, Drawing and editing, Display and preview, Files, Help, How-to tours,
App, and Whole-app workflows. `.config/test-suites.toml` says which packages and app modules
each owns, and which other suites a change to it can break ("affects"). On a pull request the
**check** jobs run only the suites the changed files reach, plus the suites those affect;
Format and Clippy always cover the whole workspace. Main, the nightly run and a run by hand run
every suite, and check that no test is left out of one. See what a change needs, or run it:

    scripts/pick-suites origin/main          # which suites, why, and the command
    scripts/pick-suites origin/main --run    # run them
    scripts/pick-suites --suite how-to --run # one suite
    scripts/pick-suites --list               # what each suite owns

A file the suites file does not know runs every suite, to be safe. When you add a crate or an
app module that belongs to an area, add it to that suite (a new `cmd-*` tool lands in Drawing
and editing unless a suite before it names it). A new area gets its own suite there, with the
packages and modules it owns moved into it and the suites it affects listed; run
`scripts/test-pick-suites` and `scripts/pick-suites --check` after.

The **How-to tours** suite plays every tool's tour (`crates/app/src/help_tours.rs`) in the app
headless, step by step, and fails when a step can no longer find the button, field or tab it
rings, so the help pictures never point at something that moved.

The **Toolpath generation** suite also checks the golden parts in `tests/golden/`: each job's
toolpaths are recalculated and the G-code compared with the file kept beside it. Cut parts came
off a real machine right; the standard parts use each kind of toolpath once and were never cut.
A change that moves the bit fails until the new G-code is checked and written again;
`tests/golden/README.md` says how to add a part and how to accept a change that is meant.

## Test coverage

The **Coverage** workflow (`.github/workflows/coverage.yml`) runs every test on Linux under
cargo-llvm-cov each night and by hand (Actions > Coverage > Run workflow). It writes the share
of lines, functions and regions the tests run to the run's summary, keeps the per-file report
as the **coverage** artifact, and publishes the line figure to the `badges` branch for the
README's badge. Test code is left out of the count. It never blocks a merge; a pull request
that changes the workflow runs it once, without publishing. To measure on your own machine:
`cargo install cargo-llvm-cov`, then `cargo llvm-cov nextest --workspace --open`.

## Keep Power-Whittle up to date

PowerWhittle lives in the [Power-Whittle](https://github.com/Power-Whittle) organization, with its
add-ons beside it. Every pull request keeps that side current too (the pull request template has the
boxes to tick):

- **The timeline.** The **Timeline** workflow (`.github/workflows/timeline.yml`) puts every
  pull request from a branch in this repository on the
  [PowerWhittle timeline](https://github.com/orgs/Power-Whittle/projects/1) by itself: In
  Progress with Start and Target set to the day it opened (a draft waits until **Ready for
  review**), then Done with Target set to the day it merged. Each release gets its own entry
  too, "Released vX.Y.Z", marked Done on the day its tag was made (to add a missed one, use
  Actions > Timeline > Run workflow with the tag). Dates are Pacific time. You only
  touch the board for things the workflow can't know, such as an issue the pull request fixes
  or a target date further out. Pull requests from forks aren't added; a maintainer adds them.
  The workflow needs the repository secret `PROJECT_TOKEN`: a classic personal access token of
  NoobyNull's with only the **project** scope (fine-grained tokens can't reach a board owned
  by a personal account). Without it the workflow warns and skips. When the token expires,
  make a new one the same way and replace the secret under Settings > Secrets and variables >
  Actions.
- **The repository's home.** This repository is Power-Whittle/PowerWhittle; it moved there
  from NoobyNull/Cut-Craft, which GitHub forwards. Never create a repository named
  NoobyNull/Cut-Craft: it would end the forwarding that older installs rely on for updates.
  The release-only copy that came before the move is archived as
  Power-Whittle/PowerWhittle-old-mirror.
- **The add-ons and the org.** When a change touches where add-ons, updates or links point
  (the updater's homes, add-on repositories, links shown in the app), check the matching
  Power-Whittle repository and the organization settings still agree.

## Auto-merge

A pull request NoobyNull opens (by hand or from one of his Claude threads) merges by itself once
the required checks pass. The **Auto-merge** workflow (`.github/workflows/auto-merge.yml`) turns
GitHub's auto-merge on for it; branch protection still decides when the merge happens. It leaves
alone pull requests from anyone else, from forks, drafts (until **Ready for review**), and ones
that don't target `main`, so a stack of pull requests based on each other's branches never
merges into itself. To stop one merging, mark it draft. Turning auto-merge off on its page only lasts until the
next push or edit, which turns it back on.

The workflow needs the `AUTO_MERGE_TOKEN` secret: a fine-grained token owned by NoobyNull, for
this repository only, with Contents and Pull requests read/write. Merges then count as his, so
the workflows that run on `main` (CI, Help coverage, Languages, Language packs) keep running.
GitHub's built-in token can't do that: GitHub starts no workflows for its pushes. Without the
secret the workflow warns and the pull request waits for a merge by hand.

## Pull request titles and versions

PowerWhittle's version is **0.MINOR.PATCH**, and it only changes when a release is cut, one step at
a time: usually the last number (0.6.0 → 0.6.1 → 0.6.2), and the middle one (0.6.2 → 0.7.0)
for a milestone. Merging a pull request never changes it. See "Cut a versioned release" in
[BUILDING.md](BUILDING.md).

Every pull request title still starts with a kind (the **PR title** check fails until it does),
because the release notes are sorted by it:

| Title starts with | Use it for | Release notes |
|---|---|---|
| `feat:` | a new feature, tool or option | New |
| `fix:` | a bug fix, big or small | Fixed |
| `perf:` `refactor:` `revert:` | faster, reorganized or undone code users still run | Fixed |
| any kind with `!`, e.g. `refactor!:` `feat!:` | a rewrite, or a change that breaks old project files or habits | New |
| `docs:` `chore:` `ci:` `test:` `style:` `build:` | nothing users run changes | left out |

A scope is fine: `feat(toolpaths): Drill bank`. The rule lives in `scripts/next-version`
(tests: `scripts/test-next-version`); `scripts/release-version` uses it to draft the notes.
