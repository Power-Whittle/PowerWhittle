//! The Library's tags: words the user gives files, to find them by. Kept in the Library's
//! [index](super::index) by the file's contents, so the files themselves are never written
//! to, and a file renamed, moved, or on a share mounted somewhere else next time keeps them.

use super::index::Index;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The tag that makes a picture a depth map, whatever its colours.
pub const DEPTH_MAP: &str = "depth map";

/// The tag that makes a file a favourite: kept with its tags (so it follows the file and is
/// shared like them), but never shown as one, and not one anybody can type.
const FAVOURITE: &str = "\u{1}favourite";

impl Index {
    /// `file`'s tags, in order; then those its set archive gives it, if it is in one.
    pub fn tags_of(&self, file: &Path) -> impl Iterator<Item = &str> {
        let fixed = (!self.fixed.is_empty())
            .then(|| self.fixed.get(&super::network::kept(file)))
            .flatten();
        self.own_tags_of(file)
            .chain(fixed.into_iter().flatten().map(String::as_str))
    }

    /// The tags given to `file` by hand (or kept from suggestions), in order.
    fn own_tags_of(&self, file: &Path) -> impl Iterator<Item = &str> {
        (self.tags(file).into_iter().flatten())
            .map(String::as_str)
            // favourites and My Folders are kept as tags too, never shown as one
            .filter(|t| !t.starts_with('\u{1}'))
    }

    /// The tags set archives' manifests give the models in them, by each model's path:
    /// shown and searched with their own, never saved.
    pub fn set_fixed(&mut self, fixed: impl IntoIterator<Item = (PathBuf, Vec<String>)>) {
        self.fixed = (fixed.into_iter())
            .map(|(f, tags)| (super::network::kept(&f), tags))
            .collect();
    }

    /// Whether `file` is a favourite.
    pub fn is_favourite(&self, file: &Path) -> bool {
        self.tags(file).is_some_and(|t| t.contains(FAVOURITE))
    }

    /// Makes each of `files` a favourite (`yes`) or not.
    pub fn set_favourite(&mut self, files: &[PathBuf], yes: bool) -> Result<(), String> {
        for file in files {
            if self.is_favourite(file) != yes {
                let tags = self.tags_mut(file);
                if yes {
                    tags.insert(FAVOURITE.to_owned());
                } else {
                    tags.remove(FAVOURITE);
                }
                self.tidy(file);
            }
        }
        self.save()
    }

    /// The tags any of `files` has been given (not those of a set archive, which can't be
    /// taken off), in order, once each.
    pub fn tags_of_all(&self, files: &[PathBuf]) -> BTreeSet<String> {
        files
            .iter()
            .flat_map(|f| self.own_tags_of(f))
            .map(str::to_owned)
            .collect()
    }

    /// Gives each of `files` `tag` (trimmed), unless it has it already in any letter case.
    pub fn add_tag(&mut self, files: &[PathBuf], tag: &str) -> Result<(), String> {
        let tag = tag.split_whitespace().collect::<Vec<_>>().join(" ");
        if tag.is_empty() {
            return Ok(());
        }
        for file in files {
            if !self.tags_of(file).any(|t| t.eq_ignore_ascii_case(&tag)) {
                self.tags_mut(file).insert(tag.clone());
            }
        }
        self.save()
    }

    /// Takes `tag` off each of `files`.
    pub fn remove_tag(&mut self, files: &[PathBuf], tag: &str) -> Result<(), String> {
        for file in files {
            if self.tags_of(file).any(|t| t.eq_ignore_ascii_case(tag)) {
                self.tags_mut(file).retain(|t| !t.eq_ignore_ascii_case(tag));
                self.tidy(file);
            }
        }
        self.save()
    }

    /// Whether one of `file`'s tags has `wanted` (lower case) in it.
    #[cfg(test)]
    pub fn tag_matches(&self, file: &Path, wanted: &str) -> bool {
        self.tags_of(file)
            .any(|t| t.to_lowercase().contains(wanted))
    }

    /// Whether `file` is tagged as a depth map.
    pub fn is_depth_map(&self, file: &Path) -> bool {
        self.tags_of(file).any(|t| {
            let t = t.to_lowercase();
            t == DEPTH_MAP || t == "depthmap" || t == "height map" || t == "heightmap"
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("pw-tags-{name}-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&p);
        p
    }

    fn load(at: &Path) -> Index {
        Index::load(Some(at.to_path_buf()), None)
    }

    /// Tags are kept between runs, tidied, and given once each whatever their letter case.
    #[test]
    fn kept_between_runs() {
        let at = store("kept");
        let (a, b) = (PathBuf::from("eagle.stl"), PathBuf::from("skull.stl"));
        let mut tags = load(&at);
        tags.add_tag(&[a.clone(), b.clone()], "  Birds   and skulls ")
            .unwrap();
        tags.add_tag(std::slice::from_ref(&a), "birds AND skulls")
            .unwrap();
        tags.add_tag(std::slice::from_ref(&a), "eagle").unwrap();
        tags.add_tag(std::slice::from_ref(&a), "   ").unwrap();
        let tags = load(&at);
        assert_eq!(
            tags.tags_of(&a).collect::<Vec<_>>(),
            ["Birds and skulls", "eagle"]
        );
        assert_eq!(tags.tags_of(&b).collect::<Vec<_>>(), ["Birds and skulls"]);
        assert!(tags.tag_matches(&b, "skull"));
        assert!(!tags.tag_matches(&b, "eagle"));
        std::fs::remove_file(at).unwrap();
    }

    /// A favourite is kept between runs like a tag, but isn't listed or searched as one,
    /// and a tag typed "favourite" doesn't make one.
    #[test]
    fn favourites() {
        let at = store("favourites");
        let (a, b) = (PathBuf::from("eagle.stl"), PathBuf::from("skull.stl"));
        let mut tags = load(&at);
        tags.add_tag(std::slice::from_ref(&b), "favourite").unwrap();
        tags.set_favourite(&[a.clone(), b.clone()], true).unwrap();
        tags.set_favourite(std::slice::from_ref(&b), false).unwrap();
        let mut tags = load(&at);
        assert!(tags.is_favourite(&a));
        assert!(!tags.is_favourite(&b));
        assert_eq!(tags.tags_of(&a).count(), 0);
        assert!(!tags.tag_matches(&a, "fav"));
        assert_eq!(tags.tags_of(&b).collect::<Vec<_>>(), ["favourite"]);
        tags.set_favourite(std::slice::from_ref(&a), false).unwrap();
        let waiting = load(&at).saved.waiting;
        assert_eq!(
            waiting.len(),
            1,
            "nothing left waiting for eagle: {waiting:?}"
        );
        std::fs::remove_file(at).unwrap();
    }

    #[test]
    fn removed_and_forgotten() {
        let at = store("removed");
        let (a, b) = (PathBuf::from("a.png"), PathBuf::from("b.png"));
        let mut tags = load(&at);
        tags.add_tag(&[a.clone(), b.clone()], "Depth Map").unwrap();
        assert!(tags.is_depth_map(&a));
        tags.remove_tag(std::slice::from_ref(&a), "depth map")
            .unwrap();
        assert!(!tags.is_depth_map(&a));
        tags.forget(std::slice::from_ref(&b)).unwrap();
        let tags = load(&at);
        assert!(tags.tags_of_all(&[a, b]).is_empty());
        std::fs::remove_file(at).unwrap();
    }

    /// A file on a network share keeps its tags when the share is mounted somewhere else
    /// next time (kio-fuse's mount has a new random name each session).
    #[test]
    fn kept_on_network_shares() {
        let at = store("network");
        let monday = PathBuf::from("/run/user/1000/kio-fuse-AAAAAA/smb/nas/STL/eagle.stl");
        let tuesday = PathBuf::from("/run/user/1000/kio-fuse-BBBBBB/smb/nas/STL/eagle.stl");
        let mut tags = load(&at);
        tags.add_tag(std::slice::from_ref(&monday), "bird").unwrap();
        let tags = load(&at);
        assert_eq!(tags.tags_of(&tuesday).collect::<Vec<_>>(), ["bird"]);
        std::fs::remove_file(at).unwrap();
    }
}
