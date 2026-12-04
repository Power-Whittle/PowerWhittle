//! Constraints put on by hand: the 2D view's right-click Constraints submenu and its
//! Constraints drop-down. Both list the rules for the selected shapes; one that would clash
//! is greyed with the reason (first come, first stay: it is never added). With two shapes,
//! the one picked last stays still (drawn magenta) and the other moves; Choose in the
//! drop-down picks another to stay still, as in a tool's form.

use super::CutCraftApp;
use crate::gui::{self, MenuItem};
use eframe::egui;
use powerwhittle_core::Change;
use powerwhittle_core::constraint::{Constraint, HAND_KINDS, Picked, Refused, can_add, offers};
use powerwhittle_core::document::EntityId;
use powerwhittle_core::geometry::{Point, polyline_distance};
use powerwhittle_core::nodes::node_near;
use powerwhittle_core::selection::End;
use powerwhittle_core::snap::SnapKind;
use powerwhittle_i18n::tr;

impl CutCraftApp {
    /// The selected vectors, in pick order.
    fn rule_shapes(&self) -> Vec<EntityId> {
        (self.doc.selection.iter().copied())
            .filter(|id| self.doc.vectors.contains_key(id))
            .collect()
    }

    /// The shape a rule between two shapes leaves still: the one picked last, or the one
    /// chosen; none unless two shapes are selected.
    pub(super) fn rule_references(&self) -> Vec<EntityId> {
        if self.rule_shapes().len() == 2 {
            self.doc.selection.references(1, End::Last)
        } else {
            Vec::new()
        }
    }

    /// The shapes drawn magenta in the 2D view: the open form's, else while a Constraints
    /// menu is open or a shape to stay still is being chosen, the rule's.
    pub(super) fn shown_references(&self) -> Vec<EntityId> {
        if self.form.is_some() {
            self.form_references()
        } else if self.rules_shown.take() || self.keep_rule_reference {
            self.rule_references()
        } else {
            Vec::new()
        }
    }

    /// The selection as rules see it: one shape, or two with the still one first. `near`
    /// (a right-click) tells which side of a many-sided shape is meant, on the shape
    /// nearest it; a node picked in Node Edit is what Fixed holds.
    fn rule_picks(&self, near: Option<Point>) -> Vec<Picked> {
        let shapes = self.rule_shapes();
        let gap = |id: &EntityId| {
            near.map_or(f64::INFINITY, |at| {
                polyline_distance(&self.doc.vectors[id].flatten(0.01), at)
            })
        };
        let clicked = shapes
            .iter()
            .min_by(|a, b| gap(a).total_cmp(&gap(b)))
            .copied();
        let node = |vector: EntityId| match &self.picked_nodes[..] {
            [one] if one.vector == vector => {
                node_near(&self.doc.vectors[&vector], one.at.into(), one.reach)
            }
            _ => None,
        };
        let pick = |vector| Picked {
            vector,
            near: near.filter(|_| clicked == Some(vector)),
            node: node(vector),
        };
        match shapes[..] {
            [one] => vec![pick(one)],
            [a, b] => {
                let still = self.rule_references().first().copied().unwrap_or(b);
                let moving = if still == a { b } else { a };
                vec![pick(still), pick(moving)]
            }
            _ => Vec::new(),
        }
    }

    /// The six rules as menu items for the selection: `all` lists those that don't fit too
    /// (the drop-down), else only those that fit (the right-click menu).
    pub(super) fn rule_items(&self, near: Option<Point>, all: bool) -> Vec<MenuItem> {
        self.rules_shown.set(self.rule_shapes().len() == 2);
        offers(&self.doc, &self.rule_picks(near))
            .into_iter()
            .filter(|o| all || !matches!(o.made, Err(Refused::Unfit)))
            .map(|o| {
                let action = match o.made {
                    Ok(c) => rule_action(&c),
                    Err(Refused::Clash(clash)) => rule_action(&clash.new),
                    Err(Refused::Unfit) => format!("{}{}", gui::CONSTRAIN_UNFIT, o.kind.label()),
                };
                MenuItem::with_action(o.kind.label(), &action)
            })
            .collect()
    }

    /// The right-click menu's Constraints submenu, after Align, when a rule fits.
    pub(super) fn add_rules_submenu(&self, items: &mut Vec<MenuItem>, near: Option<Point>) {
        let rules = self.rule_items(near, false);
        if rules.is_empty() {
            return;
        }
        let at = items
            .iter()
            .position(|i| i.name == "Align")
            .map_or(items.len(), |i| i + 1);
        items.insert(at, MenuItem::submenu(SUBMENU, rules));
    }

    /// Whether a rule's menu item can be chosen now.
    pub(super) fn rule_available(&self, id: &str) -> bool {
        if id == gui::CHOOSE_RULE_REFERENCE {
            return self.rule_shapes().len() == 2;
        }
        rule_of(id).is_some_and(|c| can_add(&self.doc, &c).is_ok())
    }

    /// Why a rule's menu item is greyed: its clash, or what to select first.
    pub(super) fn rule_why(&self, id: &str) -> String {
        if id == gui::CHOOSE_RULE_REFERENCE {
            return tr!("rules-select-two");
        }
        if let Some(kind) = id.strip_prefix(gui::CONSTRAIN_UNFIT) {
            let kind = HAND_KINDS.iter().find(|k| k.label() == kind);
            return tr!(match kind {
                Some(SnapKind::Horizontal | SnapKind::Vertical) => "rules-select-line",
                Some(SnapKind::Parallel) => "rules-select-two-lines",
                Some(SnapKind::Equal) => "rules-select-two-alike",
                Some(SnapKind::Concentric) => "rules-select-two-round",
                _ => "rules-select-one",
            });
        }
        rule_of(id)
            .and_then(|c| can_add(&self.doc, &c).err())
            .map_or_else(String::new, |clash| clash.words())
    }

    /// A rule's menu item chosen: added as one undo step, unless it would clash.
    pub(super) fn add_rule(&mut self, id: &str) {
        if id == gui::CHOOSE_RULE_REFERENCE {
            if self.rule_available(id) {
                self.keep_rule_reference = true;
                self.start_choosing(1);
                self.status
                    .set_message(&tr!("status-choose-rule-reference"));
            }
            return;
        }
        let Some(c) = rule_of(id) else {
            self.status.set_message(&self.rule_why(id));
            return;
        };
        if let Err(clash) = can_add(&self.doc, &c) {
            self.status.set_message(&clash.words());
            return;
        }
        self.keep_rule_reference = false;
        let mut kept = self.doc.constraints.clone();
        kept.push(c);
        let mut change = Change::builder(&self.doc);
        change.set_constraints(kept);
        let words = tr!("status-rule-added", kind = c.to.kind().label());
        self.record(Ok(change.finish()), &words);
    }

    /// A shape chosen to stay still is kept only while two shapes are selected.
    pub(super) fn forget_rule_reference(&mut self) {
        if self.keep_rule_reference && self.rule_shapes().len() != 2 {
            self.keep_rule_reference = false;
        }
    }

    /// The 2D view's Constraints drop-down: the six rules for the selection, the shape that
    /// stays still, and Choose.
    pub(super) fn rule_bar(&mut self, ui: &mut egui::Ui) {
        use powerwhittle_bug_report::hint::HoverHint;
        if self.keep_rule_reference && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.keep_rule_reference = false;
            self.choosing_reference = None;
        }
        let mut chosen = None;
        let bar = egui::ComboBox::from_id_salt("rule_bar")
            .selected_text(tr!("views-rules"))
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .height(ui.ctx().content_rect().height())
            .show_ui(ui, |ui| {
                for item in self.rule_items(None, true) {
                    let name = crate::tool_names::menu_item_name(&item);
                    let on = self.rule_available(&item.action);
                    let mut response = ui.add_enabled(on, egui::Button::new(name));
                    if let Some(about) = rule_about(&item.action) {
                        response = response.on_hover_hint(about);
                    }
                    response = response.on_disabled_hover_text(self.rule_why(&item.action));
                    if response.clicked() {
                        chosen = Some(item.action);
                        ui.close();
                    }
                }
                ui.separator();
                let choose = MenuItem::with_action(CHOOSE, gui::CHOOSE_RULE_REFERENCE);
                let on = self.rule_available(&choose.action);
                let name = crate::tool_names::menu_item_name(&choose);
                let response = ui
                    .add_enabled(on, egui::Button::new(name))
                    .on_hover_hint(tr!("rules-choose-hover"))
                    .on_disabled_hover_text(self.rule_why(&choose.action));
                if response.clicked() {
                    chosen = Some(choose.action);
                    ui.close();
                }
            });
        bar.response.on_hover_hint(tr!("views-rules.tooltip"));
        if let Some(action) = chosen {
            self.add_rule(&action);
        }
    }
}

/// The right-click submenu's name.
const SUBMENU: &str = "Constraints";
/// The drop-down's item that chooses the shape to stay still.
const CHOOSE: &str = "Choose Which Stays Still…";

/// Every name the Constraints menus show, for the checks on their translations.
#[cfg(test)]
pub(crate) fn rule_menu_names() -> Vec<MenuItem> {
    let rules = HAND_KINDS
        .iter()
        .map(|k| MenuItem::with_action(k.label(), ""))
        .collect();
    vec![
        MenuItem::submenu(SUBMENU, rules),
        MenuItem::with_action(CHOOSE, ""),
    ]
}

fn rule_action(c: &Constraint) -> String {
    let json = serde_json::to_string(c).expect("a constraint serialises");
    format!("{}{json}", gui::CONSTRAIN)
}

fn rule_of(id: &str) -> Option<Constraint> {
    serde_json::from_str(id.strip_prefix(gui::CONSTRAIN)?).ok()
}

/// What a rule's menu item does, shown on hover.
pub(crate) fn rule_about(id: &str) -> Option<String> {
    let c = rule_of(id)?;
    let kind = c.to.kind();
    let still = if c.to.vectors().any(|v| v != c.vector) {
        tr!("rules-about-still")
    } else {
        String::new()
    };
    Some(tr!(
        "rules-about",
        kind = kind.label(),
        means = kind.explain(),
        still = still
    ))
}
