//! What is drawn: the job as its toolpaths carve it (the preview), or the model as it is
//! drawn.

/// The two things Final Rendering can draw.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Source {
    /// What the toolpaths leave: the preview's carved material.
    #[default]
    AsCarved,
    /// The model (the relief, the components) as drawn, before any cutting.
    AsDesigned,
}

/// Where the toolpath preview stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preview {
    /// None made yet.
    None,
    /// Made before the job last changed.
    OutOfDate,
    /// Made since the job last changed.
    UpToDate,
}

/// Why the picture is not of what was asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Note {
    /// As carved was asked for, but the job has no toolpaths: drawn as designed instead.
    NoToolpaths,
}

/// What to draw and how to get it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan {
    pub source: Source,
    /// The preview is made again first.
    pub preview_first: bool,
    pub note: Option<Note>,
}

/// What to draw when `asked` is picked on a job with `toolpaths` toolpaths and its preview
/// `preview`: as carved needs toolpaths (without them it falls back to as designed, saying
/// so) and a preview made since the last change (else one is made first).
pub fn plan(asked: Source, toolpaths: usize, preview: Preview) -> Plan {
    match asked {
        Source::AsDesigned => Plan {
            source: Source::AsDesigned,
            preview_first: false,
            note: None,
        },
        Source::AsCarved if toolpaths == 0 => Plan {
            source: Source::AsDesigned,
            preview_first: false,
            note: Some(Note::NoToolpaths),
        },
        Source::AsCarved => Plan {
            source: Source::AsCarved,
            preview_first: preview != Preview::UpToDate,
            note: None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_carved_with_no_toolpaths_falls_back_to_as_designed_and_says_so() {
        let p = plan(Source::AsCarved, 0, Preview::None);
        assert_eq!(p.source, Source::AsDesigned);
        assert_eq!(p.note, Some(Note::NoToolpaths));
        assert!(!p.preview_first);
    }

    #[test]
    fn as_carved_makes_the_preview_first_unless_it_is_up_to_date() {
        for (preview, first) in [
            (Preview::None, true),
            (Preview::OutOfDate, true),
            (Preview::UpToDate, false),
        ] {
            let p = plan(Source::AsCarved, 3, preview);
            assert_eq!(
                (p.source, p.preview_first, p.note),
                (Source::AsCarved, first, None)
            );
        }
    }

    #[test]
    fn as_designed_never_needs_a_preview() {
        for preview in [Preview::None, Preview::OutOfDate, Preview::UpToDate] {
            let p = plan(Source::AsDesigned, 5, preview);
            assert_eq!(p, plan(Source::AsDesigned, 0, Preview::None));
            assert!(!p.preview_first && p.note.is_none());
        }
        assert_eq!(Source::default(), Source::AsCarved);
    }
}
