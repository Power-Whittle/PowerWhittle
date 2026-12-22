//! How a knife post writes the knife axis (C) through a file: each toolpath's headings turned
//! into C by the machine's blade zero and direction, carried on from one move to the next so
//! the blade never snaps back at a whole turn, the shortest way round from one toolpath to the
//! next, and unwound by whole turns only while the knife is lifted clear.

use powerwhittle_core::knife_axis::{KnifeAxis, nearest};

/// The knife axis as the file has left it.
#[derive(Debug, Default)]
pub struct Turning {
    axis: KnifeAxis,
    /// C as last written.
    c: Option<f64>,
    /// The heading of the toolpath's move it was written for; `None` at a toolpath's start.
    heading: Option<f64>,
}

impl Turning {
    pub fn new(axis: KnifeAxis) -> Self {
        Self {
            axis,
            ..Self::default()
        }
    }

    /// A new toolpath starts: its first heading is reached the shortest way round.
    pub fn next_toolpath(&mut self) {
        self.heading = None;
    }

    /// C for the next move, whose blade faces `heading` at its end; `lifted` when the move
    /// is clear of the material all the way, where whole turns may be taken off.
    pub fn c(&mut self, heading: f64, lifted: bool) -> f64 {
        let target = self.axis.c_for(heading);
        let mut c = match (self.c, self.heading) {
            // within a toolpath its headings already turn the way the blade does
            (Some(c), Some(was)) => c + target - self.axis.c_for(was),
            (Some(c), None) => nearest(target, c),
            (None, _) => target,
        };
        if lifted && let Some(unwound) = self.axis.unwound(c) {
            c = unwound;
        }
        self.c = Some(c);
        self.heading = Some(heading);
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_carries_on_past_a_whole_turn_and_unwinds_only_when_lifted() {
        let mut t = Turning::new(KnifeAxis {
            unwind_after: 1,
            ..KnifeAxis::default()
        });
        for h in [0.0, 120.0, 240.0, 360.0] {
            t.c(h, false);
        }
        assert!(
            (t.c(400.0, false) - 400.0).abs() < 1e-9,
            "never snaps back cutting"
        );
        assert!((t.c(400.0, true) - 40.0).abs() < 1e-9, "unwound lifted");
        // the next toolpath starts the shortest way round from where C is
        t.next_toolpath();
        assert!((t.c(-310.0, true) - 50.0).abs() < 1e-9);
    }
}
