//! Use, beside Go to under what the checks before cutting find: where one number is known to
//! put a finding right (the machine's own limit, the material's thickness), it goes to the
//! toolpath's form and fills that number in. Only that toolpath changes, not its bit in the
//! Bit Library, and nothing is cut differently until Calculate.

use super::{CutCraftApp, Value, depth, egui};
use powerwhittle_core::document::{EntityId, Job, Units};
use powerwhittle_core::preflight::{Finding, Instead, Place};
use powerwhittle_i18n::tr;

/// Numbers to fill in on a toolpath's form.
#[derive(Debug, PartialEq)]
pub(super) struct Fill {
    /// Each setting, as a JSON pointer into the form's settings, with its number.
    settings: Vec<(String, f64)>,
    place: Place,
    /// The setting to ring: the first of these the form has.
    keys: [&'static str; 2],
    /// The number, as the button says it: "4000 mm/min".
    pub(super) shown: String,
    /// What was done, for the status bar.
    said: String,
}

/// What `instead` fills in on the form of a `strategy` toolpath cut with the bit named
/// `bit_name`, set as `params`; `None` when that form
/// has no such setting, or the number would not be enough.
fn fill(
    instead: Instead,
    (strategy, bit_name): (&str, &str),
    params: &Value,
    job: &Job,
) -> Option<Fill> {
    let units = job.units;
    let bit = || bit_at(params, bit_name);
    let one = |key: &str, value: f64| {
        let at = format!("{}/{key}", bit()?);
        params.pointer(&at)?;
        Some(vec![(at, value)])
    };
    Some(match instead {
        Instead::Feed(rate) => {
            let shown = units.feed(rate, 0);
            Fill {
                settings: one("feed_rate", rate)?,
                place: Place::Bit,
                keys: ["tool", "tools"],
                said: tr!("check-list-used-feed", value = shown.clone()),
                shown,
            }
        }
        Instead::Plunge(rate) => {
            let shown = units.feed(rate, 0);
            Fill {
                settings: one("plunge_rate", rate)?,
                place: Place::Bit,
                keys: ["tool", "tools"],
                said: tr!("check-list-used-plunge", value = shown.clone()),
                shown,
            }
        }
        Instead::Spindle(rpm) => {
            let bit = bit()?;
            let now = |key: &str| params.pointer(&format!("{bit}/{key}"))?.as_f64();
            // each tooth keeps its bite, with what is on the form now
            let feed = now("feed_rate")? * rpm / now("spindle_speed").filter(|&s| s > 0.0)?;
            let shown = format!("{rpm:.0} rpm");
            Fill {
                settings: vec![
                    (format!("{bit}/spindle_speed"), rpm),
                    (format!("{bit}/feed_rate"), feed),
                ],
                place: Place::Bit,
                keys: ["tool", "tools"],
                said: tr!(
                    "check-list-used-spindle",
                    value = shown.clone(),
                    feed = units.feed(feed, 0)
                ),
                shown,
            }
        }
        Instead::MaterialDepth => {
            let (key, _) = depth::too_deep(strategy, params, job.thickness)?;
            let start = params["start_depth"].as_f64().unwrap_or(0.0);
            let deep = job.thickness - start;
            if key == "start_depth" || deep <= 0.0 {
                return None;
            }
            // another setting may go too deep as well: then no one number is enough
            let mut after = params.clone();
            after[key] = deep.into();
            if depth::too_deep(strategy, &after, job.thickness).is_some() {
                return None;
            }
            let shown = length(deep, units);
            Fill {
                settings: vec![(format!("/{key}"), deep)],
                place: Place::Depth,
                keys: [key, key],
                said: tr!("check-list-used-depth", value = shown.clone()),
                shown,
            }
        }
    })
}

/// Where the form's settings have the bit named `name`.
fn bit_at(params: &Value, name: &str) -> Option<String> {
    if params["tool"]["name"] == name {
        return Some("/tool".to_owned());
    }
    let tools = params["tools"].as_array()?;
    let at = tools.iter().position(|t| t["name"] == name)?;
    Some(format!("/tools/{at}"))
}

/// `mm` as a form's box shows it.
fn length(mm: f64, units: Units) -> String {
    let (per, unit) = crate::form::shown_in("mm", units).unwrap_or((1.0, "mm"));
    format!("{} {unit}", super::trimmed(mm / per))
}

impl CutCraftApp {
    /// What Use fills in for `finding`; `None` when no one number is known to put it right.
    pub(super) fn fill_for(&self, finding: &Finding) -> Option<Fill> {
        let (instead, id) = (finding.instead?, finding.toolpath?);
        let toolpath = self.doc.toolpaths.get(&id)?;
        // a form open on it, as it is set now
        let params = self.form_on(id).unwrap_or(&toolpath.params);
        let (strategy, bit) = (&toolpath.strategy, &toolpath.tool.name);
        fill(instead, (strategy, bit), params, &self.doc.job)
    }

    fn form_on(&self, id: EntityId) -> Option<&Value> {
        let form = self.form.as_ref().filter(|f| f.editing == Some(id))?;
        Some(&form.params)
    }

    /// Use: the toolpath's form open, the number filled in and ringed, Calculate left to the
    /// person.
    pub(super) fn use_instead(&mut self, ctx: &egui::Context, finding: &Finding) {
        let Some(place) = self.fill_for(finding).map(|f| f.place) else {
            return;
        };
        self.go_to(ctx, finding, place);
        // it may be refused (an add-on not agreed to, which says so itself)
        let open = finding
            .toolpath
            .is_some_and(|id| self.form_on(id).is_some());
        let Some(fill) = self.fill_for(finding).filter(|_| open) else {
            return;
        };
        let Some(form) = &mut self.form else { return };
        for (at, value) in &fill.settings {
            if let Some(setting) = form.params.pointer_mut(at) {
                *setting = (*value).into();
            }
        }
        form.dirty = true;
        // rung as it is now, not taken for changed since
        self.ring_setting(ctx, &fill.keys);
        self.status.set_message(&fill.said);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn job() -> Job {
        Job {
            thickness: 20.0,
            ..Job::default()
        }
    }

    fn filled(instead: Instead, params: &Value) -> Option<Vec<(String, f64)>> {
        fill(instead, ("profile_toolpath", "End Mill"), params, &job()).map(|f| f.settings)
    }

    #[test]
    fn a_feed_goes_to_the_toolpaths_own_bit() {
        let one = json!({"tool": {"name": "End Mill", "feed_rate": 6000.0}});
        let at = |at: &str| Some(vec![(at.to_owned(), 4000.0)]);
        assert_eq!(filled(Instead::Feed(4000.0), &one), at("/tool/feed_rate"));
        let list =
            json!({"tools": [{"name": "Ball Nose"}, {"name": "End Mill", "feed_rate": 6000.0}]});
        assert_eq!(
            filled(Instead::Feed(4000.0), &list),
            at("/tools/1/feed_rate")
        );
        let other = json!({"tool": {"name": "V-Bit"}});
        assert_eq!(
            filled(Instead::Feed(4000.0), &other),
            None,
            "not that bit any more"
        );
    }

    #[test]
    fn a_spindle_speed_takes_the_feed_with_it() {
        let bit =
            json!({"tool": {"name": "End Mill", "feed_rate": 3000.0, "spindle_speed": 30000.0}});
        assert_eq!(
            filled(Instead::Spindle(24000.0), &bit),
            Some(vec![
                ("/tool/spindle_speed".to_owned(), 24000.0),
                ("/tool/feed_rate".to_owned(), 2400.0),
            ])
        );
    }

    #[test]
    fn a_depth_ends_at_the_bottom_of_the_material_or_is_not_offered() {
        let depth = |params: Value| filled(Instead::MaterialDepth, &params);
        let ends = |mm: f64| Some(vec![("/depth".to_owned(), mm)]);
        assert_eq!(
            depth(json!({"start_depth": 0.0, "depth": 25.0})),
            ends(20.0)
        );
        assert_eq!(
            depth(json!({"start_depth": 5.0, "depth": 18.0})),
            ends(15.0)
        );
        assert_eq!(
            depth(json!({"start_depth": 0.0, "depth": 5.0})),
            None,
            "not its depth that goes too deep"
        );
        assert_eq!(depth(json!({"start_depth": 22.0, "depth": 5.0})), None);
    }
}
