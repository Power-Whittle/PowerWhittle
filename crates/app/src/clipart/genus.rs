//! Where each tag sits in the tag tree: its places in the family tree PowerWhittle knows
//! (`genus.txt`: an eagle is in Animals ▸ Birds and in Patriotic and Military), and where it
//! was put by hand. A tag can be in several places, and a file is shown in each place any of
//! its tags is. A tag typed with `/` in it is its own place (`gifts/kids` is kids in gifts),
//! and a tag no place knows is under Unsorted.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::LazyLock;

/// The place of tags no place knows.
pub const UNSORTED: &str = "Unsorted";

/// The places PowerWhittle knows each tag in, by tag.
static KNOWN: LazyLock<HashMap<String, Vec<String>>> =
    LazyLock::new(|| read(include_str!("genus.txt")));

/// Every place `text` names, by each tag it lists.
fn read(text: &str) -> HashMap<String, Vec<String>> {
    let mut known: HashMap<String, Vec<String>> = HashMap::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((place, tags)) = line.split_once('=') else {
            continue;
        };
        for tag in tags.split('|').map(|t| t.trim().to_lowercase()) {
            let places = known.entry(tag).or_default();
            if !places.iter().any(|p| p == place.trim()) {
                places.push(place.trim().to_owned());
            }
        }
    }
    known
}

/// Every place PowerWhittle knows, and each inside another, in order.
pub fn known_places() -> BTreeSet<String> {
    KNOWN.values().flatten().cloned().collect()
}

/// Where tags were put by hand: each tag's places beyond those PowerWhittle knows, and the
/// known places it was taken out of. Kept in the library's sidecar with the tags, so it goes
/// with the library and computers sharing it share it; where two disagree, the later wins.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Placed {
    pub added: BTreeMap<String, BTreeSet<String>>,
    pub taken_out: BTreeMap<String, BTreeSet<String>>,
    /// When it last changed, in milliseconds since 1970.
    pub changed: u64,
}

impl Placed {
    /// Whether nothing was ever put anywhere by hand (and so not written down).
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.taken_out.is_empty() && self.changed == 0
    }

    /// Puts `tag` in `place` too (`yes`), or takes it out.
    pub fn put(&mut self, tag: &str, place: &str, yes: bool) {
        let tag = word(tag);
        let known = known_of(&tag).iter().any(|p| p == place);
        let (add, out) = if yes { (!known, false) } else { (false, known) };
        let set = |map: &mut BTreeMap<String, BTreeSet<String>>, on: bool| {
            let places = map.entry(tag.clone()).or_default();
            if on {
                places.insert(place.to_owned());
            } else {
                places.remove(place);
            }
            if places.is_empty() {
                map.remove(&tag);
            }
        };
        set(&mut self.added, add);
        set(&mut self.taken_out, out);
    }

    /// Every place anything was put by hand, in order.
    pub fn places(&self) -> BTreeSet<String> {
        self.added.values().flatten().cloned().collect()
    }
}

/// The places PowerWhittle knows `tag` (lower case) in; a plural finds its tag.
fn known_of(tag: &str) -> &'static [String] {
    known(tag).map_or(&[], |(_, places)| places.as_slice())
}

/// The tag PowerWhittle knows `tag` (lower case) as, a plural as its singular, and its
/// places.
fn known(tag: &str) -> Option<(&'static str, &'static Vec<String>)> {
    let singular = [tag.strip_suffix("es"), tag.strip_suffix('s')];
    (std::iter::once(Some(tag)).chain(singular))
        .flatten()
        .find_map(|t| KNOWN.get_key_value(t))
        .map(|(word, places)| (word.as_str(), places))
}

/// `tag` as the tree names it: lower case, and a known plural as its singular.
fn word(tag: &str) -> String {
    let tag = tag.to_lowercase();
    known(&tag).map_or(tag, |(word, _)| word.to_owned())
}

/// Where `tag` sits in the tree, each place ending in the tag itself
/// (`Animals/Birds/eagle`): typed with `/`, as typed; else in the places known for it and
/// put by hand, less those taken out; else under [`UNSORTED`].
pub fn places(tag: &str, placed: &Placed) -> Vec<String> {
    let tag = (tag.split('/'))
        .map(|p| {
            p.split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .to_lowercase()
        })
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("/");
    if tag.is_empty() || tag.contains('/') {
        return (!tag.is_empty()).then_some(tag).into_iter().collect();
    }
    let tag = word(&tag);
    let out = placed.taken_out.get(&tag);
    let mut found: Vec<String> = (known_of(&tag).iter())
        .filter(|p| out.is_none_or(|o| !o.contains(*p)))
        .chain(placed.added.get(&tag).into_iter().flatten())
        .map(|p| format!("{p}/{tag}"))
        .collect();
    found.dedup();
    if found.is_empty() {
        found.push(format!("{UNSORTED}/{tag}"));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tag_sits_in_every_place_it_belongs() {
        let none = Placed::default();
        let eagle = places("Eagle", &none);
        assert!(
            eagle.contains(&"Animals/Birds/eagle".to_owned()),
            "{eagle:?}"
        );
        assert!(
            eagle.contains(&"Patriotic and Military/eagle".to_owned()),
            "{eagle:?}"
        );
        assert_eq!(places("eagles", &none), eagle, "a plural finds its tag");
        assert_eq!(places("0330 thing", &none), ["Unsorted/0330 thing"]);
        assert_eq!(
            places("Gifts / Kids", &none),
            ["gifts/kids"],
            "typed with /"
        );
        assert_eq!(places("  ", &none), Vec::<String>::new());
    }

    #[test]
    fn a_tag_put_by_hand_moves_in_and_out() {
        let mut placed = Placed::default();
        placed.put("eagle", "Gifts", true);
        placed.put("eagle", "Patriotic and Military", false);
        let eagle = places("eagle", &placed);
        assert!(eagle.contains(&"Gifts/eagle".to_owned()));
        assert!(
            !eagle.iter().any(|p| p.starts_with("Patriotic")),
            "{eagle:?}"
        );
        placed.put("bull", "Animals/Farm", false);
        assert_eq!(
            places("bull", &placed),
            ["Unsorted/bull"],
            "out of every place"
        );
        placed.put("eagle", "Gifts", false);
        placed.put("eagle", "Patriotic and Military", true);
        assert_eq!(
            placed.added.len() + placed.taken_out.len(),
            1,
            "only bull's is kept"
        );
    }

    #[test]
    fn every_line_of_the_family_tree_reads() {
        for line in include_str!("genus.txt").lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (place, tags) = line.split_once('=').expect("place = tags");
            assert!(
                !place.trim().is_empty() && !tags.trim().is_empty(),
                "{line}"
            );
            assert!(tags.split('|').all(|t| !t.trim().is_empty()), "{line}");
        }
    }
}
