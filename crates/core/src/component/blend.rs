//! Blend: Merge and Low joins rounded over a radius, so a component flows into what is under
//! it with a fillet instead of a sharp crease.

use super::{Combine, Component};

/// The lower of `a` and `b`, rounded over `k` where they come within `k` of each other: the
/// polynomial smooth minimum, at most `k / 4` below the true one (where they are equal).
/// [inf] the standard quadratic smooth min.
pub fn smooth_min(a: f64, b: f64, k: f64) -> f64 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k / 4.0
}

/// The higher of `a` and `b`, rounded the same way: at most `k / 4` above the true one.
pub fn smooth_max(a: f64, b: f64, k: f64) -> f64 {
    -smooth_min(-a, -b, k)
}

impl Combine {
    /// [`Self::apply`] with the join rounded over `blend` mm: Merge and Low only (the others
    /// have no crease to round); `blend` 0 is exactly [`Self::apply`].
    pub fn blended(self, under: f64, height: f64, blend: f64) -> f64 {
        match self {
            _ if blend <= 0.0 => self.apply(under, height),
            Self::Merge => smooth_max(under, height, blend),
            Self::Low => smooth_min(under, height, blend),
            _ => self.apply(under, height),
        }
    }
}

impl Component {
    /// Its `height` combined onto what is `under` it (`None`: nothing, the zero plane), its
    /// blend rounding the join. With nothing under it there is no join, so nothing to round.
    pub fn onto(&self, under: Option<f64>, height: f64) -> f64 {
        match under {
            Some(under) => self.combine.blended(under, height, self.blend),
            None => self.combine.apply(0.0, height),
        }
    }
}
