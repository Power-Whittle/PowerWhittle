//! The turntable: the job turning, one picture a frame, saved as a looping GIF, a folder of
//! numbered PNG frames, or both. Here are its settings and its sums: how many frames, the
//! angle of each, each frame's seed and each file's name.
//!
//! A full turn goes once round and loops without a seam; a swing rocks the job either side of
//! where it starts, slowing at each end, and loops back to the start.

/// How the job turns.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Turn {
    /// Once round, 360°.
    #[default]
    Full,
    /// Rocked either way from the start, this many degrees from one end to the other.
    Swing,
}

/// The swing's width when nothing else is set, degrees end to end.
pub const SWING: f64 = 60.0;
/// The widths a swing may be, degrees.
pub const SWINGS: std::ops::RangeInclusive<f64> = 5.0..=180.0;
/// The turntable's length when nothing else is set, seconds.
pub const SECONDS: f64 = 6.0;
/// The lengths it may be, seconds.
pub const LENGTHS: std::ops::RangeInclusive<f64> = 1.0..=60.0;
/// Frames a second for a GIF when nothing else is set: smooth enough, and a smaller file.
pub const GIF_FPS: u32 = 15;
/// Frames a second for PNG frames when nothing else is set: film's rate, for video editors.
pub const FRAMES_FPS: u32 = 24;
/// The frame rates it may have.
pub const RATES: std::ops::RangeInclusive<u32> = 5..=60;

/// The turntable's settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub turn: Turn,
    /// A swing's width, degrees end to end.
    pub swing: f64,
    pub seconds: f64,
    /// Frames a second, when set by hand; `None`: as the formats ticked suit.
    pub fps: Option<u32>,
    /// Saved as a looping GIF.
    pub gif: bool,
    /// Saved as a folder of numbered PNG frames.
    pub frames: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            turn: Turn::Full,
            swing: SWING,
            seconds: SECONDS,
            fps: None,
            gif: true,
            frames: false,
        }
    }
}

impl Settings {
    /// Frames a second: the one set, or 24 when PNG frames are ticked (for a video editor)
    /// and 15 for a GIF alone.
    pub fn fps(&self) -> u32 {
        self.fps
            .unwrap_or(if self.frames { FRAMES_FPS } else { GIF_FPS })
    }

    /// How many frames it makes.
    pub fn count(&self) -> usize {
        count(self.seconds, self.fps())
    }

    /// Each frame's turn from where the job starts, degrees.
    pub fn angles(&self) -> Vec<f64> {
        angles(self.turn, self.swing, self.count())
    }
}

/// Frames in `seconds` at `fps`: never fewer than two, so it moves.
pub fn count(seconds: f64, fps: u32) -> usize {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a few thousand frames at most"
    )]
    let n = (seconds.max(0.0) * f64::from(fps)).round() as usize;
    n.max(2)
}

/// Each of `count` frames' turn from the start, degrees. A full turn steps evenly round and
/// stops one step short of 360, so the loop has no repeated frame; a swing of `swing`
/// degrees rocks half of it either way, slowing at each end.
#[expect(clippy::cast_precision_loss, reason = "frame counts")]
pub fn angles(turn: Turn, swing: f64, count: usize) -> Vec<f64> {
    (0..count)
        .map(|i| {
            let share = i as f64 / count as f64;
            match turn {
                Turn::Full => 360.0 * share,
                Turn::Swing => swing / 2.0 * (std::f64::consts::TAU * share).sin(),
            }
        })
        .collect()
}

/// Frame `frame`'s seed: the same frame always gets the same one, so it comes out the same
/// every time, and each frame its own.
pub fn seed(frame: usize) -> u32 {
    let n = u32::try_from(frame).unwrap_or(u32::MAX);
    n.wrapping_mul(0x9E37_79B9).wrapping_add(0x7F4A_7C15)
}

/// Frame `frame`'s file (counted from 0): `stem_0001.png` and on, numbered from 1 with four
/// figures, so they sort in order.
pub fn frame_name(stem: &str, frame: usize) -> String {
    format!("{stem}_{:04}.png", frame + 1)
}

/// A GIF frame's time at `fps`, hundredths of a second (all a GIF can say), never under 2:
/// browsers show anything quicker slowly.
pub fn gif_delay(fps: u32) -> u16 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a frame's time in hundredths"
    )]
    let delay = (100.0 / f64::from(fps.max(1))).round() as u16;
    delay.max(2)
}

/// Which of `count` frames the GIF's colours are picked from: `most` spread evenly through,
/// first and last among them.
pub fn sampled(count: usize, most: usize) -> Vec<usize> {
    if count <= most {
        return (0..count).collect();
    }
    let most = most.max(2);
    let mut picked: Vec<usize> = (0..most).map(|k| k * (count - 1) / (most - 1)).collect();
    picked.dedup();
    picked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turntable_s_length_and_rate_make_its_frame_count() {
        assert_eq!(count(6.0, 15), 90);
        assert_eq!(count(6.0, 24), 144);
        assert_eq!(count(0.1, 5), 2, "never fewer than two");
        let mut s = Settings::default();
        assert_eq!((s.fps(), s.count()), (15, 90), "a GIF alone: 15 a second");
        s.frames = true;
        assert_eq!(s.fps(), 24, "PNG frames ticked: 24 a second");
        s.fps = Some(10);
        assert_eq!(s.fps(), 10, "a rate set by hand wins");
    }

    #[test]
    fn a_full_turn_steps_evenly_round_and_loops_without_a_repeat() {
        let a = angles(Turn::Full, SWING, 8);
        assert_eq!(a.len(), 8);
        assert_eq!(a[0], 0.0, "it starts where the view is");
        for pair in a.windows(2) {
            assert!((pair[1] - pair[0] - 45.0).abs() < 1e-9, "{a:?}");
        }
        assert!(
            (a[7] - 315.0).abs() < 1e-9,
            "one step short of 360: no repeated frame"
        );
    }

    #[test]
    fn a_swing_rocks_half_its_width_either_way_and_comes_back() {
        let a = angles(Turn::Swing, 60.0, 12);
        assert_eq!(a[0], 0.0, "it starts where the view is");
        let most = a.iter().copied().fold(f64::MIN, f64::max);
        let least = a.iter().copied().fold(f64::MAX, f64::min);
        assert!((most - 30.0).abs() < 1e-9, "{a:?}");
        assert!((least + 30.0).abs() < 1e-9, "{a:?}");
        assert!(a.iter().all(|x| x.abs() <= 30.0 + 1e-9));
        // slowest at the ends, quickest through the middle
        assert!((a[1] - a[0]).abs() > (a[3] - a[2]).abs());
        // the last frame leads back into the first
        assert!(a[11] < 0.0 && a[11] > -30.0);
    }

    #[test]
    fn each_frame_has_its_own_seed_and_the_same_one_every_time() {
        assert_eq!(seed(7), seed(7));
        let seeds: std::collections::HashSet<u32> = (0..1000).map(seed).collect();
        assert_eq!(seeds.len(), 1000);
    }

    #[test]
    fn frame_files_are_numbered_from_one_in_four_figures() {
        assert_eq!(frame_name("sign", 0), "sign_0001.png");
        assert_eq!(frame_name("sign", 143), "sign_0144.png");
        let mut names: Vec<String> = (0..12).map(|i| frame_name("a", i)).collect();
        let order = names.clone();
        names.sort();
        assert_eq!(names, order, "they sort in order");
    }

    #[test]
    fn a_gif_frame_lasts_its_share_of_a_second_in_hundredths() {
        assert_eq!(gif_delay(15), 7);
        assert_eq!(gif_delay(25), 4);
        assert_eq!(gif_delay(10), 10);
        assert_eq!(gif_delay(60), 2, "never under two hundredths");
    }

    #[test]
    fn the_gif_s_colours_come_from_frames_spread_through_it() {
        assert_eq!(sampled(5, 8), vec![0, 1, 2, 3, 4]);
        let picked = sampled(90, 8);
        assert_eq!(picked.len(), 8);
        assert_eq!((picked[0], picked[7]), (0, 89));
    }
}
