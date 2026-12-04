use super::*;

/// A photo `w` × `h` of a grey floor with a brown slab on it: a trapezoid, wide at the right.
fn photo(w: usize, h: usize) -> Vec<u8> {
    let mut rgb = Vec::with_capacity(w * h * 3);
    for y in 0..h {
        for x in 0..w {
            #[allow(clippy::cast_precision_loss)]
            let (fx, fy) = (x as f64 / w as f64, y as f64 / h as f64);
            // slab from x 0.1 to 0.9; top edge slants from 0.3 down to 0.15
            let top = 0.3 - 0.15 * (fx - 0.1) / 0.8;
            let slab = (0.1..=0.9).contains(&fx) && fy >= top && fy <= 1.0 - top;
            // a little speckle in both, as a photo has
            #[allow(clippy::cast_possible_truncation)]
            let n = ((x * 7 + y * 13) % 9) as u8;
            let px = if slab {
                [150 + n, 95 + n, 50 + n]
            } else {
                [120 + n, 122 + n, 125 + n]
            };
            rgb.extend_from_slice(&px);
        }
    }
    rgb
}

#[test]
fn the_slab_is_found_on_its_background() {
    let (w, h) = (800, 500);
    let edge = find_edge(&photo(w, h), w, h, 30.0);
    assert!(edge.len() >= 4 && edge.len() <= 60, "{} points", edge.len());
    let (mut l, mut r, mut t, mut b) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for [x, y] in &edge {
        (l, r, t, b) = (l.min(*x), r.max(*x), t.min(*y), b.max(*y));
    }
    // within a few pixels of the slab drawn
    assert!((l - 80.0).abs() < 8.0 && (r - 720.0).abs() < 8.0, "{l} {r}");
    assert!((t - 75.0).abs() < 8.0 && (b - 425.0).abs() < 8.0, "{t} {b}");
}

#[test]
fn a_plain_photo_has_no_slab() {
    let rgb = vec![128u8; 200 * 100 * 3];
    assert_eq!(find_edge(&rgb, 200, 100, 30.0), Vec::<[f64; 2]>::new());
}

#[test]
fn a_measure_line_or_typed_size_gives_the_slab_its_size() {
    let mut s = Slab {
        edge: vec![
            [100.0, 100.0],
            [500.0, 100.0],
            [500.0, 300.0],
            [100.0, 300.0],
        ],
        bark: 0.0,
        ..Slab::default()
    };
    assert!(s.shaped([600, 400]).is_none(), "no size yet");
    // 200 px measured as 254 mm: 1.27 mm a pixel
    s.measure = Some(Measure {
        from: [100.0, 100.0],
        to: [300.0, 100.0],
        mm: 254.0,
    });
    let got = s.shaped([600, 400]).unwrap();
    assert!((got.length - 508.0).abs() < 1e-9 && (got.width - 254.0).abs() < 1e-9);
    // the sheet's Y runs up: the photo's top edge is the sheet's far edge
    assert!(got.outline.contains(&[0.0, 254.0]));
    assert_eq!(got.corners[0], [100.0 / 600.0, 300.0 / 400.0]);
    // a typed length wins, and the line is then a check
    s.overall = [1000.0, 0.0];
    let got = s.shaped([600, 400]).unwrap();
    assert!((got.length - 1000.0).abs() < 1e-9 && (got.width - 500.0).abs() < 1e-9);
    assert!((s.measure_reads().unwrap() - 500.0).abs() < 1e-9);
}

#[test]
fn bark_comes_off_all_round() {
    let square = [[0.0, 0.0], [100.0, 0.0], [100.0, 100.0], [0.0, 100.0]];
    for ring in [square.to_vec(), square.iter().rev().copied().collect()] {
        let mut got = inset(&ring, 10.0);
        got.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
        let want = [[10.0, 10.0], [10.0, 90.0], [90.0, 10.0], [90.0, 90.0]];
        for (g, w) in got.iter().zip(want) {
            assert!(
                (g[0] - w[0]).abs() < 1e-9 && (g[1] - w[1]).abs() < 1e-9,
                "{got:?}"
            );
        }
    }
    assert_eq!(inset(&square, 60.0), Vec::<[f64; 2]>::new(), "nothing left");
}

#[test]
fn a_slab_standing_up_the_photo_has_its_length_down_it() {
    let s = Slab {
        edge: vec![[100.0, 50.0], [300.0, 50.0], [300.0, 450.0], [100.0, 450.0]],
        overall: [1000.0, 500.0],
        bark: 0.0,
        ..Slab::default()
    };
    assert!(s.upright());
    let got = s.shaped([400, 500]).unwrap();
    assert!((got.length - 1000.0).abs() < 1e-9 && (got.width - 500.0).abs() < 1e-9);
    // there and back
    let p = [180.0, 320.0];
    let back = s.to_photo(s.to_sheet(p).unwrap()).unwrap();
    assert!((back[0] - p[0]).abs() < 1e-9 && (back[1] - p[1]).abs() < 1e-9);
    // the sheet's corner is where the edge starts on the photo, and its far corner the other
    assert_eq!(got.corners[0], [100.0 / 400.0, 50.0 / 500.0]);
    assert_eq!(got.corners[2], [300.0 / 400.0, 450.0 / 500.0]);
}
