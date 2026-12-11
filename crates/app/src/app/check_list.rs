//! The checks before cutting as Save Toolpaths and the Analyse tab show them: every check
//! by name, waiting, running or checked while they run, then passed, to read and tick,
//! must fix or not checked (with why), each with a ? that opens its help. A warning is
//! ticked as read before the toolpaths are saved or sent, one at a time or all at once with
//! Tick all ⚠; Options ▸ Toolpaths' Save without ticking warnings lets plain warnings
//! through unticked, still shown. Errors and risks of damage are never let through so.

use super::go_to::{self, Asked};
use super::{CutCraftApp, Info, egui};
use powerwhittle_bug_report::hint::HoverHint;
use powerwhittle_core::preflight::{Check, Finding, Phase, Severity};
use powerwhittle_i18n::tr;

/// The help page about all the checks.
pub(super) const OVERVIEW: &str = "checks_before_cutting";

/// What the list says while the checks run: each check's place in the run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Now {
    Waiting,
    Running,
    Checked,
}

/// How a check came out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    Passed,
    /// Found a risk of damage to the machine: never saved or sent while it is so.
    Damage,
    /// Found something to read and tick.
    Warning,
    /// Found something that must be fixed before saving.
    MustFix,
    /// Could not be made (the reason is beside it).
    NotChecked,
}

/// Where `check` is while the checks are on `phase` (`None` before any has started).
pub(super) fn running(check: Check, phase: Option<Phase>) -> Now {
    match phase {
        Some(now) if check.phase() < now => Now::Checked,
        Some(now) if check.phase() == now => Now::Running,
        _ => Now::Waiting,
    }
}

/// How `check` came out, from what was `found` and the checks `skipped`.
pub(super) fn outcome(check: Check, found: &[Finding], skipped: &[(Check, String)]) -> Outcome {
    let mine = || found.iter().filter(|f| f.check == check);
    if mine().any(|f| f.severity == Severity::Damage) {
        Outcome::Damage
    } else if mine().any(|f| f.severity == Severity::Error) {
        Outcome::MustFix
    } else if mine().next().is_some() {
        Outcome::Warning
    } else if skipped.iter().any(|(c, _)| *c == check) {
        Outcome::NotChecked
    } else {
        Outcome::Passed
    }
}

/// The line over the finished list: how many checks passed, are to read and tick, must be
/// fixed and could not be made.
pub(super) fn summary(found: &[Finding], skipped: &[(Check, String)]) -> String {
    let count = |o: Outcome| {
        Check::ALL
            .iter()
            .filter(|&&c| outcome(c, found, skipped) == o)
            .count()
    };
    let mut parts = vec![tr!(
        "check-list-count-passed",
        count = count(Outcome::Passed)
    )];
    let warnings = count(Outcome::Warning);
    if warnings > 0 {
        parts.push(tr!("check-list-count-to-read", count = warnings));
    }
    let damage = count(Outcome::Damage);
    if damage > 0 {
        parts.push(tr!("check-list-count-damage", count = damage));
    }
    let errors = count(Outcome::MustFix);
    if errors > 0 {
        parts.push(tr!("check-list-count-must-fix", count = errors));
    }
    let skipped = count(Outcome::NotChecked);
    if skipped > 0 {
        parts.push(tr!("check-list-count-not-checked", count = skipped));
    }
    parts.join(" · ")
}

/// How wide the status column is, so the names line up whatever each status says.
const STATUS_WIDTH: f32 = 22.0;

impl CutCraftApp {
    /// The checks before cutting: the heading with its ?, then every check while they run
    /// or once they have, with what each found; the warnings are ticked as read here.
    /// `found` is `None` while they run or once they were cancelled. With `fill` the list
    /// takes all the height left under it (Save Toolpaths, its buttons pinned below), else
    /// a box of [`ROWS_SHOWN`] lines. What was pressed that the caller sees to, once it has
    /// drawn the list: Check Again, or a Go to under what a check found.
    pub(super) fn check_list(
        &mut self,
        ui: &mut egui::Ui,
        found: Option<&[Finding]>,
        skipped: &[(Check, String)],
        fill: bool,
    ) -> Option<Asked> {
        let mut help = None;
        ui.horizontal(|ui| {
            ui.strong(tr!("check-list-checks-before-cutting"));
            if help_button(ui, &tr!("check-list-what-each-check-looks-for")) {
                help = Some(OVERVIEW);
            }
        });
        let mut asked = None;
        match found {
            None if self.checking() => {
                let phase = self.busy.as_ref().and_then(|b| Phase::of_stage(&b.stage()));
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(tr!("check-list-checking-the-toolpaths-a-big"));
                });
                rows_area(ui, fill, |ui| {
                    for check in Check::ALL {
                        if let Some(topic) = running_row(ui, check, running(check, phase)) {
                            help = Some(topic);
                        }
                    }
                });
            }
            None => {
                asked = self.checks_waiting(ui).then_some(Asked::Again);
            }
            Some(found) => {
                self.summary_lines(ui, found, skipped);
                rows_area(ui, fill, |ui| {
                    self.tick_all_button(ui, found);
                    // what needs a look first, then what passed, then what was not checked
                    let mut order = Check::ALL;
                    order.sort_by_key(|&c| match outcome(c, found, skipped) {
                        Outcome::Damage | Outcome::MustFix => 0,
                        Outcome::Warning => 1,
                        Outcome::Passed => 2,
                        Outcome::NotChecked => 3,
                    });
                    for check in order {
                        let (topic, going) = self.outcome_row(ui, check, found, skipped);
                        help = topic.or(help);
                        asked = going.or(asked.take());
                    }
                });
            }
        }
        if let Some(topic) = help {
            self.info = Some(Info::Help(topic));
        }
        asked
    }

    /// The summary of what the checks found, then what holds up saving: read each ⚠ and
    /// tick it, or, with Options ▸ Toolpaths' Save without ticking warnings, that saving does
    /// not wait for the ticks.
    fn summary_lines(&self, ui: &mut egui::Ui, found: &[Finding], skipped: &[(Check, String)]) {
        ui.label(summary(found, skipped));
        if found.iter().any(|f| f.severity == Severity::Damage) {
            ui.colored_label(ui.visuals().error_fg_color, tr!("check-list-refused"));
        }
        let warnings = super::output::to_tick(found);
        let ticks = self.ticks(found);
        if warnings.iter().any(|w| !ticks.contains(w)) {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                tr!("check-list-read-each-and-tick"),
            );
        } else if warnings.iter().any(|w| !self.acknowledged.contains(w)) {
            ui.weak(tr!("check-list-warnings-do-not-wait"));
        }
    }

    /// Tick all ⚠ at the head of the list, or Untick all once every ⚠ is ticked: in the
    /// list's own box, so the Analyse tab grows no taller. Nothing without a ⚠.
    fn tick_all_button(&mut self, ui: &mut egui::Ui, found: &[Finding]) {
        let warnings = super::output::to_tick(found);
        if warnings.is_empty() {
            return;
        }
        if warnings.iter().all(|w| self.acknowledged.contains(w)) {
            if (ui.small_button(tr!("check-list-untick-all")))
                .on_hover_hint(tr!("check-list-untick-all-hint"))
                .clicked()
            {
                for w in &warnings {
                    self.acknowledged.remove(w);
                }
            }
        } else if (ui.small_button(tr!("check-list-tick-all")))
            .on_hover_hint(tr!("check-list-tick-all-hint"))
            .clicked()
        {
            self.acknowledged.extend(warnings);
        }
    }

    /// One check once the checks have run: how it came out, then each thing it found (a
    /// warning with its tick box) and the buttons that go to where it is put right; the
    /// help topic when its ? was pressed, and the Go to pressed.
    fn outcome_row(
        &mut self,
        ui: &mut egui::Ui,
        check: Check,
        found: &[Finding],
        skipped: &[(Check, String)],
    ) -> (Option<&'static str>, Option<Asked>) {
        let visuals = ui.visuals().clone();
        let result = outcome(check, found, skipped);
        let (mark, colour) = match result {
            Outcome::Passed => ("✔", super::settings::ok_colour(&visuals)),
            Outcome::Warning => ("⚠", visuals.warn_fg_color),
            Outcome::Damage => ("⛔", visuals.error_fg_color),
            Outcome::MustFix => ("✖", visuals.error_fg_color),
            Outcome::NotChecked => ("–", visuals.weak_text_color()),
        };
        let why = skipped
            .iter()
            .find(|(c, _)| *c == check)
            .map(|(_, why)| why.as_str());
        let pressed = row(
            ui,
            check,
            |ui| {
                status(ui, egui::RichText::new(mark).color(colour));
            },
            why.filter(|_| result == Outcome::NotChecked),
        );
        let mut going = None;
        for f in found.iter().filter(|f| f.check == check) {
            ui.horizontal(|ui| {
                ui.add_space(STATUS_WIDTH + ui.spacing().item_spacing.x);
                ui.vertical(|ui| {
                    self.finding_line(ui, f);
                    let number = self.fill_for(f).map(|fill| fill.shown);
                    going = go_to::buttons(ui, f, number.as_deref()).or(going.take());
                });
            });
        }
        (pressed, going)
    }

    /// What a check found, in its colour, with its tick box.
    fn finding_line(&mut self, ui: &mut egui::Ui, f: &Finding) {
        let visuals = ui.visuals().clone();
        // a risk of damage to the machine has no tick: only its switch lets it past
        if f.severity == Severity::Damage {
            ui.colored_label(
                visuals.error_fg_color,
                tr!("check-list-damage-message", message = f.message.clone()),
            )
            .on_hover_hint(tr!("check-list-switch-off-to-save"));
            return;
        }
        let mut ticked = self.acknowledged.contains(&f.message);
        // an error is ticked like a warning, in red: the operator decides
        let (text, hint) = if f.severity == Severity::Error {
            (
                egui::RichText::new(tr!(
                    "check-list-must-fix-message",
                    message = f.message.clone()
                ))
                .color(visuals.error_fg_color),
                tr!("check-list-tick-to-save-with-error"),
            )
        } else {
            (
                egui::RichText::new(format!("⚠ {}", f.message)).color(visuals.warn_fg_color),
                tr!("check-list-tick-to-say-you-have"),
            )
        };
        if ui.checkbox(&mut ticked, text).on_hover_hint(hint).changed() {
            if ticked {
                self.acknowledged.insert(f.message.clone());
            } else {
                self.acknowledged.remove(&f.message);
            }
        }
    }
}

/// How many lines of checks show at once: the list scrolls within them, so it is as tall
/// while the checks run as once they have, and the buttons under it never move.
const ROWS_SHOWN: f32 = 9.0;

/// The fewest lines of checks a list that fills the window shows, however little is left.
const FEWEST_ROWS: f32 = 4.0;

/// The checks' lines, in a box of their own that scrolls: [`ROWS_SHOWN`] lines tall, or
/// with `fill` all the height left (at least [`FEWEST_ROWS`] lines).
fn rows_area(ui: &mut egui::Ui, fill: bool, rows: impl FnOnce(&mut egui::Ui)) {
    let line = ui.spacing().interact_size.y;
    let height = if fill {
        ui.available_height().max(line * FEWEST_ROWS)
    } else {
        line * ROWS_SHOWN
    };
    egui::ScrollArea::vertical()
        .id_salt("check_list_rows")
        .auto_shrink([false, false])
        .max_height(height)
        .min_scrolled_height(height)
        .show(ui, rows);
}

/// A small ? that opens help; whether it was pressed.
fn help_button(ui: &mut egui::Ui, hint: &str) -> bool {
    ui.small_button("?").on_hover_hint(hint).clicked()
}

/// The status column, always as wide, so every name starts in the same place.
fn status(ui: &mut egui::Ui, text: egui::RichText) {
    ui.add_sized(
        [STATUS_WIDTH, ui.spacing().interact_size.y],
        egui::Label::new(text),
    );
}

/// One check's line: its status (drawn by `mark`), its name (pointing at it says what it
/// protects against), why it was not checked, and its ?; the help topic when pressed.
fn row(
    ui: &mut egui::Ui,
    check: Check,
    mark: impl FnOnce(&mut egui::Ui),
    not_checked: Option<&str>,
) -> Option<&'static str> {
    let mut pressed = false;
    ui.horizontal(|ui| {
        mark(ui);
        ui.label(check.name()).on_hover_hint(check.guards());
        if let Some(why) = not_checked {
            ui.weak(tr!("check-list-not-checked", why = why));
        }
        pressed = help_button(ui, check.guards());
    });
    pressed.then_some(check.help())
}

/// One check while the checks run: waiting, running or checked.
fn running_row(ui: &mut egui::Ui, check: Check, now: Now) -> Option<&'static str> {
    row(
        ui,
        check,
        |ui| match now {
            Now::Running => {
                ui.add_sized(
                    [STATUS_WIDTH, ui.spacing().interact_size.y],
                    egui::Spinner::new(),
                );
            }
            Now::Waiting => status(ui, egui::RichText::new("○").weak()),
            Now::Checked => status(ui, egui::RichText::new("✔").weak()),
        },
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn warning(check: Check) -> Finding {
        Finding::warning(check, format!("{check:?} found something"))
    }

    #[test]
    fn checks_wait_run_and_finish_in_phase_order() {
        assert_eq!(running(Check::Rapids, None), Now::Waiting);
        let settings = Some(Phase::Settings);
        assert_eq!(running(Check::Plunges, settings), Now::Running);
        assert_eq!(running(Check::Bed, settings), Now::Waiting);
        let cutting = Some(Phase::Cutting);
        assert_eq!(running(Check::Plunges, cutting), Now::Checked);
        // the flutes are followed down each cut with the collet and spindle
        assert_eq!(running(Check::Reach, cutting), Now::Waiting);
        let collisions = Some(Phase::Collisions);
        assert_eq!(running(Check::Reach, collisions), Now::Running);
        assert_eq!(running(Check::KeepOut, cutting), Now::Checked);
        assert_eq!(running(Check::AirCutting, cutting), Now::Running);
    }

    #[test]
    fn each_check_comes_out_by_the_worst_it_found() {
        let found = vec![
            warning(Check::Reach),
            Finding::error(Check::Bed, "too big".into()),
            warning(Check::Bed),
        ];
        let skipped = vec![(Check::ZTravel, "no Z travel".to_owned())];
        assert_eq!(outcome(Check::Reach, &found, &skipped), Outcome::Warning);
        assert_eq!(outcome(Check::Bed, &found, &skipped), Outcome::MustFix);
        assert_eq!(
            outcome(Check::ZTravel, &found, &skipped),
            Outcome::NotChecked
        );
        assert_eq!(outcome(Check::Rapids, &found, &skipped), Outcome::Passed);
        let all = Check::ALL.len();
        assert_eq!(
            summary(&found, &skipped),
            format!(
                "✔ {} passed · ⚠ 1 to read · ✖ 1 must fix · 1 not checked",
                all - 3
            )
        );
        assert_eq!(summary(&[], &[]), format!("✔ {all} passed"));
    }
}
