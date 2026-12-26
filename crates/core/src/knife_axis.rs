//! A machine's knife axis (C): a motor on the head that turns a knife blade to face the way
//! it cuts (a tangential knife), instead of the blade swiveling behind its pivot as a drag
//! knife does. Toolpaths keep which way the blade faces at each move
//! ([`Toolpath::knife`](crate::toolpath::Toolpath::knife), degrees counterclockwise from +X); the
//! machine says where C counts from and which way it turns, and how far it may wind up.

use serde::{Deserialize, Serialize};

/// The letter the knife axis is written with in G-code.
pub const LETTER: &str = "C";

/// A machine's knife axis, as set in Machine Configuration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KnifeAxis {
    /// Which way the blade's edge points at C=0, in degrees counterclockwise from +X seen from
    /// above: 0 towards +X (right), 90 towards +Y (away from you), 180 towards -X, 270
    /// towards -Y. Chosen from four arrows when the knife axis is set.
    pub blade_zero: f64,
    /// +C turns the blade clockwise seen from above (most turn it counterclockwise).
    pub reverse: bool,
    /// Whole turns C may wind up either way before it is turned back while the knife is
    /// lifted out (a cable to the knife can only twist so far); 0 never turns it back.
    pub unwind_after: u32,
}

impl KnifeAxis {
    /// C for a blade facing `heading` (degrees counterclockwise from +X), counted on past a
    /// whole turn as the heading is.
    pub fn c_for(&self, heading: f64) -> f64 {
        let c = heading - self.blade_zero;
        if self.reverse { -c } else { c }
    }

    /// `c` with whole turns taken off once it has wound past [`Self::unwind_after`] turns
    /// either way; `None` when it may stay where it is.
    pub fn unwound(&self, c: f64) -> Option<f64> {
        let most = 360.0 * f64::from(self.unwind_after);
        (self.unwind_after > 0 && c.abs() >= most - 1e-9).then(|| c - (c / 360.0).round() * 360.0)
    }
}

/// `heading` (degrees) moved by whole turns to be as near `near` as it can: the shortest
/// way round from one to the other.
pub fn nearest(heading: f64, near: f64) -> f64 {
    heading - ((heading - near) / 360.0).round() * 360.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_counts_from_the_blade_zero_the_way_the_axis_turns() {
        let east = KnifeAxis::default();
        assert!((east.c_for(90.0) - 90.0).abs() < 1e-9);
        let north = KnifeAxis {
            blade_zero: 90.0,
            ..KnifeAxis::default()
        };
        assert!(north.c_for(90.0).abs() < 1e-9);
        let reversed = KnifeAxis {
            reverse: true,
            ..KnifeAxis::default()
        };
        assert!((reversed.c_for(90.0) + 90.0).abs() < 1e-9);
        // counted on past a whole turn, never snapped back
        assert!((east.c_for(450.0) - 450.0).abs() < 1e-9);
    }

    #[test]
    fn it_unwinds_only_past_its_turns() {
        let off = KnifeAxis::default();
        assert_eq!(off.unwound(10_000.0), None, "Off never unwinds");
        let one = KnifeAxis {
            unwind_after: 1,
            ..KnifeAxis::default()
        };
        assert_eq!(one.unwound(300.0), None);
        assert!((one.unwound(370.0).unwrap() - 10.0).abs() < 1e-9);
        assert!((one.unwound(-725.0).unwrap() + 5.0).abs() < 1e-9);
    }

    #[test]
    fn nearest_takes_the_shortest_way_round() {
        assert!((nearest(350.0, 0.0) + 10.0).abs() < 1e-9);
        assert!((nearest(10.0, 700.0) - 730.0).abs() < 1e-9);
    }
}
