//! The selection: a set of entities that remembers the order they were picked in, and which
//! of them the user has marked as reference shapes (numbered 1, 2, 3, drawn in magenta).
//!
//! A tool that gives one or more selected shapes a job of their own (a boundary, a mirror
//! line, a rail, a profile) asks [`Selection::references`] for them, every tool the same way:
//! the marked shapes first, in the order they were marked, then, if it needs more, the ones
//! picked at the tool's usual end of the pick order. With nothing marked that is the pick
//! order alone, as it always was.

use crate::document::EntityId;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Picked entities, each once, first picked first, and the marked ones among them in the
/// order they were marked. Saved as a list when nothing is marked, as the set it replaced was.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    picked: Vec<EntityId>,
    marks: Vec<EntityId>,
}

/// Which end of the pick order a tool takes its reference shapes from when too few are
/// marked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// The first picked (drive rails, which come before the cross-sections)
    First,
    /// The last picked (a boundary, a mirror line, a curve to follow)
    Last,
}

impl Selection {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn contains(&self, id: &EntityId) -> bool {
        self.picked.contains(id)
    }

    /// In the order they were picked.
    pub fn iter(&self) -> std::slice::Iter<'_, EntityId> {
        self.picked.iter()
    }

    pub fn len(&self) -> usize {
        self.picked.len()
    }

    pub fn is_empty(&self) -> bool {
        self.picked.is_empty()
    }

    /// The one picked last.
    pub fn last(&self) -> Option<EntityId> {
        self.picked.last().copied()
    }

    /// Adds `id` as the last picked; false if it was already there.
    pub fn insert(&mut self, id: EntityId) -> bool {
        if self.contains(&id) {
            return false;
        }
        self.picked.push(id);
        true
    }

    /// Takes `id` out, and its mark; false if it was not there.
    pub fn remove(&mut self, id: &EntityId) -> bool {
        let before = self.picked.len();
        self.picked.retain(|i| i != id);
        self.marks.retain(|i| i != id);
        self.picked.len() != before
    }

    pub fn retain(&mut self, mut keep: impl FnMut(&EntityId) -> bool) {
        self.picked.retain(&mut keep);
        let picked = &self.picked;
        self.marks.retain(|id| picked.contains(id));
    }

    pub fn clear(&mut self) {
        self.picked.clear();
        self.marks.clear();
    }

    /// The marked shapes, mark 1 first.
    pub fn marks(&self) -> &[EntityId] {
        &self.marks
    }

    /// `id`'s mark number, counting from 1.
    pub fn mark_number(&self, id: EntityId) -> Option<usize> {
        self.marks.iter().position(|&m| m == id).map(|i| i + 1)
    }

    /// Marks selected `id` as the next reference shape, or takes its mark off (the marks after
    /// it move up one). True if it is marked now.
    pub fn toggle_mark(&mut self, id: EntityId) -> bool {
        if let Some(at) = self.marks.iter().position(|&m| m == id) {
            self.marks.remove(at);
            return false;
        }
        if !self.contains(&id) {
            return false;
        }
        self.marks.push(id);
        true
    }

    /// Takes every mark off; the selection stays.
    pub fn clear_marks(&mut self) {
        self.marks.clear();
    }

    /// Keeps `old`'s marks on the shapes still selected here, in their order.
    pub fn keep_marks_from(&mut self, old: &Self) {
        self.marks = old
            .marks
            .iter()
            .copied()
            .filter(|id| self.contains(id))
            .collect();
    }

    /// The `n` (or as many as are selected) reference shapes a tool works against, every
    /// tool the same way: the marked ones in mark order, then unmarked ones from `end` of the
    /// pick order, kept in pick order.
    pub fn references(&self, n: usize, end: End) -> Vec<EntityId> {
        let mut out: Vec<EntityId> = self.marks.iter().copied().take(n).collect();
        let unmarked: Vec<EntityId> = self
            .picked
            .iter()
            .copied()
            .filter(|id| !self.marks.contains(id))
            .collect();
        let more = n.saturating_sub(out.len()).min(unmarked.len());
        match end {
            End::First => out.extend(&unmarked[..more]),
            End::Last => out.extend(&unmarked[unmarked.len() - more..]),
        }
        out
    }

    /// The selected shapes other than `references`, in pick order: what a tool works on.
    pub fn others(&self, references: &[EntityId]) -> Vec<EntityId> {
        self.picked
            .iter()
            .copied()
            .filter(|id| !references.contains(id))
            .collect()
    }
}

impl FromIterator<EntityId> for Selection {
    /// Each id once, in the order given, none marked.
    fn from_iter<I: IntoIterator<Item = EntityId>>(ids: I) -> Self {
        let mut s = Self::new();
        for id in ids {
            s.insert(id);
        }
        s
    }
}

impl<const N: usize> From<[EntityId; N]> for Selection {
    fn from(ids: [EntityId; N]) -> Self {
        ids.into_iter().collect()
    }
}

impl Extend<EntityId> for Selection {
    fn extend<I: IntoIterator<Item = EntityId>>(&mut self, ids: I) {
        for id in ids {
            self.insert(id);
        }
    }
}

impl IntoIterator for Selection {
    type Item = EntityId;
    type IntoIter = std::vec::IntoIter<EntityId>;
    fn into_iter(self) -> Self::IntoIter {
        self.picked.into_iter()
    }
}

impl<'a> IntoIterator for &'a Selection {
    type Item = &'a EntityId;
    type IntoIter = std::slice::Iter<'a, EntityId>;
    fn into_iter(self) -> Self::IntoIter {
        self.picked.iter()
    }
}

/// How a selection is saved: a plain list, or with marks, the list and the marks.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum Saved {
    Picked(Vec<EntityId>),
    Marked {
        picked: Vec<EntityId>,
        marks: Vec<EntityId>,
    },
}

impl Serialize for Selection {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        if self.marks.is_empty() {
            self.picked.serialize(s)
        } else {
            Saved::Marked {
                picked: self.picked.clone(),
                marks: self.marks.clone(),
            }
            .serialize(s)
        }
    }
}

impl<'de> Deserialize<'de> for Selection {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(match Saved::deserialize(d)? {
            Saved::Picked(ids) => ids.into_iter().collect(),
            Saved::Marked { picked, marks } => {
                let mut s: Self = picked.into_iter().collect();
                for id in marks {
                    s.toggle_mark(id);
                }
                s
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_pick_order_each_id_once() {
        let mut s: Selection = [EntityId(3), EntityId(1), EntityId(3)].into();
        assert_eq!(
            s.iter().copied().collect::<Vec<_>>(),
            [EntityId(3), EntityId(1)]
        );
        assert!(s.insert(EntityId(2)));
        assert_eq!(s.last(), Some(EntityId(2)));
        assert!(s.remove(&EntityId(3)));
        assert!(!s.contains(&EntityId(3)));
    }

    #[test]
    fn saves_as_a_list_and_reads_the_old_sets() {
        let s: Selection = [EntityId(5), EntityId(2)].into();
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(json, "[5,2]");
        let back: Selection = serde_json::from_str("[1,2,2]").unwrap();
        assert_eq!(back.len(), 2);
    }

    fn ids(v: &[u64]) -> Vec<EntityId> {
        v.iter().map(|&i| EntityId(i)).collect()
    }

    #[test]
    fn without_marks_references_come_from_the_pick_order() {
        let s: Selection = [EntityId(1), EntityId(2), EntityId(3), EntityId(4)].into();
        assert_eq!(s.references(1, End::Last), ids(&[4]));
        assert_eq!(s.references(2, End::Last), ids(&[3, 4]));
        assert_eq!(s.references(2, End::First), ids(&[1, 2]));
        assert_eq!(s.others(&ids(&[3, 4])), ids(&[1, 2]));
    }

    #[test]
    fn marked_shapes_are_the_references_in_mark_order() {
        let mut s: Selection = [EntityId(1), EntityId(2), EntityId(3), EntityId(4)].into();
        assert!(s.toggle_mark(EntityId(2)));
        assert!(s.toggle_mark(EntityId(1)));
        assert_eq!(s.mark_number(EntityId(2)), Some(1));
        assert_eq!(s.mark_number(EntityId(1)), Some(2));
        assert_eq!(s.references(1, End::Last), ids(&[2]));
        assert_eq!(s.references(2, End::First), ids(&[2, 1]));
        // fewer marks than needed: the rest from the usual end, leaving the marked out
        assert_eq!(s.references(3, End::Last), ids(&[2, 1, 4]));
        assert_eq!(s.references(3, End::First), ids(&[2, 1, 3]));
        assert_eq!(s.others(&s.references(1, End::Last)), ids(&[1, 3, 4]));
    }

    #[test]
    fn unmarking_renumbers_and_deselecting_unmarks() {
        let mut s: Selection = [EntityId(1), EntityId(2), EntityId(3)].into();
        s.toggle_mark(EntityId(3));
        s.toggle_mark(EntityId(1));
        s.toggle_mark(EntityId(2));
        assert!(!s.toggle_mark(EntityId(1)), "a second mark takes it off");
        assert_eq!(s.marks(), ids(&[3, 2]));
        s.remove(&EntityId(3));
        assert_eq!(s.mark_number(EntityId(2)), Some(1));
        assert!(
            !s.toggle_mark(EntityId(9)),
            "only a selected shape can be marked"
        );
        assert_eq!(s.marks(), ids(&[2]));
        s.clear();
        assert_eq!(s.marks(), &[] as &[EntityId]);
    }

    #[test]
    fn a_new_selection_keeps_the_marks_of_shapes_still_in_it() {
        let mut old: Selection = [EntityId(1), EntityId(2)].into();
        old.toggle_mark(EntityId(2));
        let mut new: Selection = [EntityId(2), EntityId(5)].into();
        new.keep_marks_from(&old);
        assert_eq!(new.marks(), ids(&[2]));
        let mut gone: Selection = [EntityId(5)].into();
        gone.keep_marks_from(&old);
        assert_eq!(gone.marks(), &[] as &[EntityId]);
    }

    #[test]
    fn marks_are_saved_and_a_plain_list_still_reads() {
        let mut s: Selection = [EntityId(5), EntityId(2)].into();
        s.toggle_mark(EntityId(2));
        let json = serde_json::to_string(&s).unwrap();
        let back: Selection = serde_json::from_str(&json).unwrap();
        assert_eq!(back, s);
        assert_eq!(back.marks(), ids(&[2]));
    }
}
