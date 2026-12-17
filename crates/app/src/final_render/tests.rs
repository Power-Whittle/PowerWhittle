#![allow(
    clippy::many_single_char_names,
    reason = "ray maths in its own letters"
)]

use super::*;
use powerwhittle_final_render::look::{Finish, Lighting, Stock, shine};
use powerwhittle_final_render::march::march;
use powerwhittle_final_render::scene::View;

fn card() -> Option<Card> {
    test_card()
}

/// 8 x 8 cells of 1 mm: a pocket 3 deep over columns 2..=4 and rows 2..=5, a post 2 high at
/// (6, 6) and a hole right through at (1, 6), as the processor's march tests have it.
fn small() -> Grid {
    let mut top = vec![0.0; 64];
    for r in 2..=5 {
        for c in 2..=4 {
            top[r * 8 + c] = -3.0;
        }
    }
    top[6 * 8 + 6] = 2.0;
    top[6 * 8 + 1] = f64::NAN;
    Grid {
        columns: 8,
        rows: 8,
        cell: 1.0,
        bottom: -10.0,
        top,
        under: vec![],
        paint: vec![],
    }
}

fn scene(view: View) -> Scene {
    Scene {
        view,
        light: Lighting::Workshop.light(),
        stock: Stock::Maple,
        shine: shine(Stock::Maple, Finish::Satin),
        cell: 1.0,
        painted: false,
    }
}

/// Looking down at the 8 x 8 grid, tilted `tilt` degrees about x, in perspective or not.
fn view(tilt: f64, perspective: bool) -> View {
    let (s, c) = tilt.to_radians().sin_cos();
    View {
        middle: [4.0, 4.0, -2.0],
        radius: 12.0,
        right: [1.0, 0.0, 0.0],
        up: [0.0, c, s],
        forward: [0.0, s, -c],
        half: 5.0,
        pan: [0.0, 0.0],
        eye: perspective.then_some(30.0),
    }
}

fn job(view: View, width: u32, height: u32, quality: Quality, background: Background) -> Job {
    Job {
        grid: Arc::new(small()),
        kept: Arc::default(),
        scene: scene(view),
        width,
        height,
        quality,
        background,
        exposure: 1.0,
        seed: 0,
    }
}

/// Each pixel's middle ray on the card meets what the processor's march says it meets, at
/// the same depth: the shader's march is the twin of `march.rs`.
#[test]
fn the_card_s_march_lands_where_the_processor_s_does() {
    let Some(card) = card() else {
        return;
    };
    for (tilt, perspective) in [(0.0, false), (35.0, false), (50.0, true)] {
        let v = view(tilt, perspective);
        let (w, h) = (16, 16);
        let job = job(v, w, h, Quality::Draft, Background::Transparent);
        let pyramid = job.grid.pyramid();
        let bench = Bench::new(&card, &pyramid, &[]);
        let tile = Tile {
            left: 0,
            top: 0,
            width: w,
            height: h,
        };
        let batch = Batch {
            width: w,
            height: h,
            left: 0,
            top: 0,
            tile_width: w,
            tile_height: h,
            first: 0,
            samples: 1,
            seed: 0,
        };
        bench
            .batch(&card, &job.scene.uniform(&pyramid, batch), tile)
            .expect("a batch");
        let sums = bench.sums(&card, tile, 1).expect("sums");
        let (mut met, mut checked) = (0, 0);
        for y in 0..h {
            for x in 0..w {
                let (o, d) = v.ray(w, h, f64::from(x) + 0.5, f64::from(y) + 0.5);
                #[expect(clippy::cast_possible_truncation, reason = "as the card takes it")]
                let (o, d) = (
                    powerwhittle_core::glam::Vec3::new(o[0] as f32, o[1] as f32, o[2] as f32),
                    powerwhittle_core::glam::Vec3::new(d[0] as f32, d[1] as f32, d[2] as f32),
                );
                let cpu = march(&pyramid, o, d);
                let s = sums.surface[(y * w + x) as usize];
                assert_eq!(s[7] > 0.0, cpu.is_some(), "pixel {x}, {y} at {tilt}°");
                if let Some(hit) = cpu {
                    assert!(
                        (s[3] - hit.t).abs() < 0.01,
                        "pixel {x}, {y} at {tilt}°: card {} processor {}",
                        s[3],
                        hit.t
                    );
                    met += 1;
                }
                checked += 1;
            }
        }
        // the picture shows both the material and the hole or the sky round it
        assert!(met > 0 && met < checked, "{met} of {checked} at {tilt}°");
    }
}

/// A picture warms up until its grain is under the target, and comes back the size asked,
/// see-through where it shows nothing.
#[test]
fn a_picture_warms_up_and_is_see_through_off_the_material() {
    let Some(card) = card() else {
        return;
    };
    let job = job(
        view(30.0, true),
        24,
        16,
        Quality::Draft,
        Background::Transparent,
    );
    let (stop, cancel) = (AtomicBool::new(false), AtomicBool::new(false));
    let seen = Mutex::new(vec![]);
    let picture = run(&card, &job, &stop, &cancel, |done| {
        seen.lock().unwrap().push(done);
    })
    .expect("made")
    .expect("not cancelled");
    assert_eq!((picture.width, picture.height), (24, 16));
    assert!(!picture.unfinished, "Draft is reached on a tiny picture");
    let alpha: Vec<u8> = picture.rgba.iter().skip(3).step_by(4).copied().collect();
    assert!(alpha.contains(&0) && alpha.contains(&255), "{alpha:?}");
    // the bar only goes forwards, and ends full
    let seen = seen.into_inner().unwrap();
    assert!(seen.windows(2).all(|w| w[1] >= w[0]), "{seen:?}");
    assert_eq!(seen.last(), Some(&1.0));
}

/// A turntable frame made twice with its seed comes out the same, whatever the card's pace;
/// another seed gives other grain, so frames are not all speckled alike.
#[test]
fn the_same_seed_makes_the_same_picture() {
    let Some(card) = card() else {
        return;
    };
    let make = |seed: u32| {
        let job = Job {
            seed,
            ..job(
                view(30.0, false),
                24,
                16,
                Quality::Draft,
                Background::default(),
            )
        };
        let (stop, cancel) = (AtomicBool::new(false), AtomicBool::new(false));
        run(&card, &job, &stop, &cancel, |_| {})
            .expect("made")
            .expect("not cancelled")
    };
    let first = make(powerwhittle_final_render::turntable::seed(3));
    assert_eq!(first, make(powerwhittle_final_render::turntable::seed(3)));
    assert_ne!(first, make(powerwhittle_final_render::turntable::seed(4)));
}

/// Stop keeps the picture so far, marked not finished; cancel keeps nothing.
#[test]
fn stop_keeps_the_picture_so_far_and_cancel_keeps_nothing() {
    let Some(card) = card() else {
        return;
    };
    let job = job(
        view(30.0, false),
        16,
        16,
        Quality::Best,
        Background::default(),
    );
    let (stop, cancel) = (AtomicBool::new(true), AtomicBool::new(false));
    let picture = run(&card, &job, &stop, &cancel, |_| {})
        .expect("made")
        .expect("kept");
    assert!(picture.unfinished);
    assert_eq!(picture.rgba.len(), 16 * 16 * 4);
    let cancel = AtomicBool::new(true);
    let stop = AtomicBool::new(false);
    assert_eq!(run(&card, &job, &stop, &cancel, |_| {}), Ok(None));
}

#[test]
fn a_card_with_too_few_storage_buffers_or_too_small_for_the_grid_is_refused() {
    let pyramid = small().pyramid();
    let old = wgpu::Limits::downlevel_webgl2_defaults();
    assert_eq!(fits(&old, &pyramid), Err(Failure::CardTooSmall));
    let small_card = wgpu::Limits {
        max_buffer_size: 64,
        ..wgpu::Limits::default()
    };
    assert_eq!(fits(&small_card, &pyramid), Err(Failure::TooBig));
    assert_eq!(fits(&wgpu::Limits::default(), &pyramid), Ok(()));
}

/// A second picture of the same grid uses what the card already holds; a new grid
/// replaces it.
#[test]
fn the_card_keeps_the_grid_from_one_picture_to_the_next() {
    let Some(card) = card() else {
        return;
    };
    let kept = Kept::default();
    let grid = Arc::new(small());
    let first = kept.for_grid(&card, &grid).expect("fits");
    let again = kept.for_grid(&card, &grid).expect("fits");
    assert!(Arc::ptr_eq(&first, &again));
    let other = kept.for_grid(&card, &Arc::new(small())).expect("fits");
    assert!(!Arc::ptr_eq(&first, &other));
}
