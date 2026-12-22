//! The warm-up: a picture is shown and saved only once its grain (the noise every path
//! tracer starts with) is measured under the quality's target.
//!
//! Each pixel keeps the sum of its samples' brightness and of its square, so its own
//! variance is known; the grain of the picture is the variance of each pixel's mean,
//! averaged over the pixels that show material. It falls as one over the samples taken, so
//! how far the warm-up has come is the target over the grain now.

/// How clean the picture must be before it is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Quality {
    /// Quick: a little grain left, fine for a look.
    Draft,
    /// Clean enough to share: the usual.
    #[default]
    Clean,
    /// For print and big screens: takes longest.
    Best,
}

/// The fewest samples a pixel takes before its variance is believed.
pub const LEAST_SAMPLES: u32 = 8;

impl Quality {
    pub const ALL: [Self; 3] = [Self::Draft, Self::Clean, Self::Best];

    /// The grain it stops at: the variance of a pixel's mean brightness (brightness mapped
    /// into 0..1 as `x / (1 + x)`), averaged over the picture.
    pub fn target(self) -> f64 {
        match self {
            // a standard deviation of about 1.4%, 0.7% and 0.35% of full brightness
            Self::Draft => 2.0e-4,
            Self::Clean => 5.0e-5,
            Self::Best => 1.2e-5,
        }
    }

    /// The most samples a pixel takes: a scene this cannot clear (a very slow card, a
    /// strange light) stops here, marked not finished.
    pub fn most_samples(self) -> u32 {
        match self {
            Self::Draft => 128,
            Self::Clean => 1024,
            Self::Best => 4096,
        }
    }
}

/// A pixel's brightness as the grain is measured on it: 0..1, so one very bright sample
/// (a glint) cannot hold the warm-up up for ever.
pub fn mapped(luminance: f32) -> f32 {
    let l = luminance.max(0.0);
    l / (1.0 + l)
}

/// The grain of a picture after `samples` samples a pixel: for each pixel the sum of its
/// mapped brightness and of its square (`moments`) and how much of it shows material
/// (`coverage`, summed as the samples are), the variance of its mean, averaged over the
/// pixels that show any material. The processor's twin of `measure` in `trace.wgsl`.
pub fn grain(moments: &[[f32; 2]], coverage: &[f32], samples: u32) -> f64 {
    let n = f64::from(samples.max(1));
    let (mut sum, mut count) = (0.0, 0u64);
    for (m, &c) in moments.iter().zip(coverage) {
        if c <= 0.0 {
            continue;
        }
        sum += variance_of_mean(*m, n);
        count += 1;
    }
    if count == 0 {
        return 0.0;
    }
    #[expect(clippy::cast_precision_loss, reason = "a pixel count")]
    let count = count as f64;
    sum / count
}

/// The variance of a pixel's mean after `n` samples whose sums are `moments`.
fn variance_of_mean([s1, s2]: [f32; 2], n: f64) -> f64 {
    let mean = f64::from(s1) / n;
    let spread = (f64::from(s2) / n - mean * mean).max(0.0);
    spread / (n - 1.0).max(1.0)
}

/// Where a warm-up is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Warm {
    /// Not clean yet: this far, 0 to 1.
    Warming(f32),
    /// Under the target: show it.
    Ready,
    /// The most samples taken and still over the target: shown, but marked not finished.
    Capped,
}

/// One picture's warm-up: the samples taken so far and the grain measured after them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WarmUp {
    pub quality: Quality,
    pub samples: u32,
    pub grain: Option<f64>,
    /// The most of the way it has been shown: a noisy early measure can fall back, the bar
    /// never does.
    pub shown: f32,
}

impl WarmUp {
    pub fn new(quality: Quality) -> Self {
        Self {
            quality,
            samples: 0,
            grain: None,
            shown: 0.0,
        }
    }

    /// `samples` more samples taken a pixel, after which the grain measured `grain`.
    pub fn add(&mut self, samples: u32, grain: f64) -> Warm {
        self.samples += samples;
        self.grain = Some(grain);
        match self.state() {
            Warm::Warming(part) => {
                self.shown = self.shown.max(part);
                Warm::Warming(self.shown)
            }
            done => done,
        }
    }

    /// `samples` more samples taken a pixel, between checks: the grain is not looked at.
    pub fn taken(&mut self, samples: u32) {
        self.samples += samples;
    }

    /// The sample count the grain is next looked at: [`LEAST_SAMPLES`], then each about an
    /// eighth more than the last (in whole eights), up to the quality's most. The same
    /// counts however the batches fall, so the same picture always stops at the same place.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "sample counts"
    )]
    pub fn next_check(&self) -> u32 {
        let most = self.quality.most_samples();
        let mut at = LEAST_SAMPLES;
        while at <= self.samples && at < most {
            let more = (f64::from(at) * 1.125 / 8.0).ceil() as u32 * 8;
            at = more.max(at + 8).min(most);
        }
        at.max(self.samples)
    }

    /// Where it is now.
    #[expect(clippy::cast_possible_truncation, reason = "a share in 0..=1")]
    pub fn state(&self) -> Warm {
        let Some(grain) = self.grain else {
            return Warm::Warming(0.0);
        };
        let target = self.quality.target();
        if self.samples >= LEAST_SAMPLES && grain <= target {
            return Warm::Ready;
        }
        let most = self.quality.most_samples();
        if self.samples >= most {
            return Warm::Capped;
        }
        // grain falls as one over the samples: the share of the samples needed taken so
        // far, or of the most allowed if that comes sooner
        let by_grain = if grain > 0.0 { target / grain } else { 1.0 };
        let by_count = f64::from(self.samples) / f64::from(most);
        let least = f64::from(self.samples) / f64::from(LEAST_SAMPLES);
        Warm::Warming((by_grain.max(by_count).min(least).min(0.99)) as f32)
    }

    /// The samples to take next, after `last` samples took `seconds`: as many as fit in
    /// [`BATCH_SECONDS`] at the pace measured, at least one, and no more than
    /// [`MOST_A_BATCH`], so no single piece of work keeps the card long (Windows stops one
    /// that runs over about two seconds).
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a small count"
    )]
    pub fn next_batch(last: u32, seconds: f64) -> u32 {
        if last == 0 || seconds <= 0.0 {
            return 1;
        }
        let each = seconds / f64::from(last);
        ((BATCH_SECONDS / each).floor() as u32).clamp(1, MOST_A_BATCH)
    }
}

/// How long one batch of samples is meant to keep the card, seconds: short enough that the
/// window stays smooth and far under the two seconds Windows allows.
pub const BATCH_SECONDS: f64 = 0.03;
/// The most samples a pixel in one batch.
pub const MOST_A_BATCH: u32 = 16;

#[cfg(test)]
mod tests {
    use super::*;

    /// `n` samples of each pixel alternating between `low` and `high`.
    fn sums(pixels: usize, n: u32, low: f32, high: f32) -> (Vec<[f32; 2]>, Vec<f32>) {
        let (mut s1, mut s2) = (0.0, 0.0);
        for i in 0..n {
            let v = if i % 2 == 0 { low } else { high };
            s1 += v;
            s2 += v * v;
        }
        #[expect(clippy::cast_precision_loss, reason = "a small count")]
        let covered = n as f32;
        (vec![[s1, s2]; pixels], vec![covered; pixels])
    }

    #[test]
    fn grain_is_the_variance_of_each_pixel_s_mean_and_falls_as_samples_grow() {
        let (m, c) = sums(10, 16, 0.4, 0.6);
        // each sample 0.1 off the mean of 0.5: a variance of 0.01, of the mean 0.01 / 15
        let g16 = grain(&m, &c, 16);
        assert!((g16 - 0.01 / 15.0).abs() < 1e-6, "{g16}");
        let (m, c) = sums(10, 64, 0.4, 0.6);
        let g64 = grain(&m, &c, 64);
        assert!(g64 < g16 / 3.5, "{g64} vs {g16}");
    }

    #[test]
    fn pixels_showing_only_background_are_not_counted() {
        let (mut m, mut c) = sums(4, 16, 0.4, 0.6);
        let one = grain(&m, &c, 16);
        // background: no material, always the same
        m.extend([[0.0, 0.0]; 4]);
        c.extend([0.0; 4]);
        assert_eq!(grain(&m, &c, 16), one);
        assert_eq!(grain(&[[0.0, 0.0]], &[0.0], 16), 0.0);
    }

    #[test]
    fn nothing_is_ready_until_the_grain_is_under_the_target() {
        let mut w = WarmUp::new(Quality::Clean);
        assert_eq!(w.state(), Warm::Warming(0.0));
        // over the target: warming, part way
        let Warm::Warming(part) = w.add(16, Quality::Clean.target() * 4.0) else {
            panic!("still warming");
        };
        assert!((part - 0.25).abs() < 1e-6, "{part}");
        // under it: ready
        assert_eq!(w.add(48, Quality::Clean.target() * 0.9), Warm::Ready);
    }

    #[test]
    fn a_clean_first_look_still_waits_for_the_least_samples() {
        // a flat, evenly lit picture measures no grain at once, but two samples prove nothing
        let mut w = WarmUp::new(Quality::Best);
        assert!(matches!(w.add(2, 0.0), Warm::Warming(p) if p < 1.0));
        assert_eq!(w.add(LEAST_SAMPLES, 0.0), Warm::Ready);
    }

    #[test]
    fn the_warm_up_stops_at_the_most_samples_and_says_so() {
        let mut w = WarmUp::new(Quality::Draft);
        let most = Quality::Draft.most_samples();
        assert!(matches!(w.add(most - 1, 1.0), Warm::Warming(_)));
        assert_eq!(w.add(1, 1.0), Warm::Capped);
    }

    #[test]
    fn the_share_warmed_never_goes_back() {
        // one sample measures almost no grain; the next few measure more: the bar holds
        let mut w = WarmUp::new(Quality::Clean);
        let Warm::Warming(first) = w.add(1, 0.0) else {
            panic!("still warming");
        };
        let Warm::Warming(then) = w.add(1, Quality::Clean.target() * 20.0) else {
            panic!("still warming");
        };
        assert!(then >= first, "{first} then {then}");
    }

    #[test]
    fn better_quality_wants_less_grain_and_allows_more_samples() {
        let [draft, clean, best] = Quality::ALL;
        assert!(draft.target() > clean.target() && clean.target() > best.target());
        assert!(draft.most_samples() < clean.most_samples());
        assert!(clean.most_samples() < best.most_samples());
        assert_eq!(Quality::default(), Quality::Clean);
    }

    #[test]
    fn batches_fill_a_short_slice_of_time_and_never_run_long() {
        assert_eq!(WarmUp::next_batch(0, 0.0), 1);
        // one sample took 3 ms: ten fit in 30 ms
        assert_eq!(WarmUp::next_batch(1, 0.003), 10);
        // fast card: capped
        assert_eq!(WarmUp::next_batch(4, 0.0001), MOST_A_BATCH);
        // slow card: one at a time
        assert_eq!(WarmUp::next_batch(1, 0.5), 1);
    }

    #[test]
    fn grain_is_looked_at_on_the_same_sample_counts_however_the_batches_fall() {
        // however the card's pace splits the work, the checks land on the same counts: so the
        // same picture stops after the same samples, and comes out the same every time
        let checks = |sizes: &[u32]| {
            let mut warm = WarmUp::new(Quality::Best);
            let mut looked = vec![];
            for &size in sizes.iter().cycle().take(10_000) {
                if warm.samples >= Quality::Best.most_samples() {
                    break;
                }
                let samples = size.min(warm.next_check() - warm.samples);
                if warm.samples + samples == warm.next_check() {
                    warm.add(samples, 1.0);
                    looked.push(warm.samples);
                } else {
                    warm.taken(samples);
                }
            }
            looked
        };
        let a = checks(&[1, 16, 3]);
        let b = checks(&[16]);
        let n = a.len().min(b.len());
        assert!(n > 10);
        assert_eq!(a[..n], b[..n]);
        assert_eq!(a[0], LEAST_SAMPLES);
        // close enough together that it never runs far past the target
        for pair in a.windows(2) {
            assert!(pair[1] > pair[0] && f64::from(pair[1]) <= f64::from(pair[0]) * 1.2 + 8.0);
        }
        assert!(a.iter().all(|&s| s <= Quality::Best.most_samples()));
        assert!(
            a.contains(&Quality::Best.most_samples()),
            "the cap is looked at too"
        );
    }

    #[test]
    fn mapped_brightness_stays_under_one() {
        assert_eq!(mapped(0.0), 0.0);
        assert!((mapped(1.0) - 0.5).abs() < 1e-6);
        assert!(mapped(1.0e5) < 1.0);
        assert_eq!(mapped(-1.0), 0.0);
    }
}
