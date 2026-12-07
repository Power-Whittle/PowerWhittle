use super::*;
use std::path::PathBuf;

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cut-craft-preview-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A square pyramid 10 wide and 5 high, its peak at the centre, closed underneath.
fn pyramid() -> Vec<[DVec3; 3]> {
    let peak = DVec3::new(5.0, 5.0, 5.0);
    let c = [
        DVec3::new(0.0, 0.0, 0.0),
        DVec3::new(10.0, 0.0, 0.0),
        DVec3::new(10.0, 10.0, 0.0),
        DVec3::new(0.0, 10.0, 0.0),
    ];
    // its sides, and its base closing it as a model's is
    (0..4)
        .map(|i| [c[i], c[(i + 1) % 4], peak])
        .chain([[c[0], c[2], c[1]], [c[0], c[3], c[2]]])
        .collect()
}

fn alpha(image: &RgbaImage, x: u32, y: u32) -> u8 {
    image.get_pixel(x, y).0[3]
}

fn brightness(image: &RgbaImage, x: u32, y: u32) -> u32 {
    image.get_pixel(x, y).0[..3]
        .iter()
        .map(|&c| u32::from(c))
        .sum()
}

/// A model lying down is seen from above, filling the picture but for a margin: solid where it is,
/// clear round it.
#[test]
fn model_seen_from_above() {
    let image = shade_triangles(&pyramid()).unwrap();
    assert_eq!(image.dimensions(), (SIZE, SIZE));
    assert_eq!(alpha(&image, SIZE / 2, SIZE / 2), 255);
    assert_eq!(alpha(&image, 1, 1), 0, "the margin is clear");
}

/// Light comes from the top left, so the faces turned that way are brighter: the shape
/// reads as raised, not as a flat silhouette.
#[test]
fn lit_from_top_left() {
    let image = shade_triangles(&pyramid()).unwrap();
    let (q, h) = (SIZE / 4, SIZE / 2);
    let left = brightness(&image, q, h);
    let right = brightness(&image, SIZE - q, h);
    let top = brightness(&image, h, q);
    let bottom = brightness(&image, h, SIZE - q);
    assert!(left > right, "left {left} right {right}");
    assert!(top > bottom, "top {top} bottom {bottom}");
}

/// A long model keeps its proportions: it is not stretched to the square.
#[test]
fn keeps_proportions() {
    let long: Vec<_> = pyramid()
        .into_iter()
        .map(|t| t.map(|p| DVec3::new(p.x * 4.0, p.y, p.z)))
        .collect();
    let image = shade_triangles(&long).unwrap();
    assert_eq!(alpha(&image, SIZE / 2, SIZE / 2), 255);
    assert_eq!(
        alpha(&image, SIZE / 2, SIZE / 5),
        0,
        "above a flat model is clear"
    );
}

#[test]
fn nothing_to_see() {
    assert!(shade_triangles(&[]).is_none());
}

/// Reading a model is the slow part, so a tile's preview keeps the larger one shown when
/// the pointer rests on it too; and a tile's preview is made from a larger one kept.
#[test]
fn a_tiles_preview_keeps_the_larger_one_too() {
    let dir = temp("large-too");
    let stl = dir.join("pyramid.stl");
    std::fs::write(&stl, fmt_export_as_stl::binary_stl(&pyramid())).unwrap();
    let cache = dir.join("cache");
    let small = preview_at(&stl, None, Some(&cache), SIZE).unwrap();
    assert_eq!(small.dimensions(), (SIZE, SIZE));
    let kept = stamp(&stl).unwrap();
    let large = cache.join(cache_name(kept, LARGE));
    assert_eq!(image::image_dimensions(&large).unwrap(), (LARGE, LARGE));
    // the model unreadable, its tile's preview comes from the larger one
    std::fs::remove_file(cache.join(cache_name(kept, SIZE))).unwrap();
    std::fs::write(&stl, b"no longer a model").unwrap();
    let from_large = made(&stl, None, Some(&cache), SIZE, Some(kept), &How::default());
    assert_eq!(from_large.0.unwrap().dimensions(), (SIZE, SIZE));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn renders_stl_and_clipart_files() {
    use powerwhittle_core::component::{Combine, Component};
    use powerwhittle_core::geometry::{Point, Rect};
    let dir = temp("files");
    let stl = dir.join("pyramid.STL");
    std::fs::write(&stl, fmt_export_as_stl::binary_stl(&pyramid())).unwrap();
    assert_eq!(alpha(&render(&stl).unwrap(), SIZE / 2, SIZE / 2), 255);

    // a 4 x 2 block, but for its top left cell
    let area = Rect {
        min: Point::ZERO,
        max: Point::new(4.0, 2.0),
    };
    let k = Component::from_fn("blocks", Combine::Add, area, 1.0, |p| {
        (p.x > 1.0 || p.y < 1.0).then_some(p.x)
    });
    let clip = dir.join("blocks.ccclip");
    std::fs::write(&clip, fmt_export_as_3d_clipart::clip_bytes(&k).unwrap()).unwrap();
    let image = render(&clip).unwrap();
    assert_eq!(alpha(&image, SIZE / 2 + 2, SIZE / 2 + 2), 255);
    assert_eq!(alpha(&image, SIZE / 2, 2), 0);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A file that is not a model says so, naming it, rather than showing a blank tile.
#[test]
fn a_broken_file_says_so() {
    let dir = temp("broken");
    let bad = dir.join("broken.stl");
    std::fs::write(&bad, "not a model").unwrap();
    let e = render(&bad).unwrap_err();
    assert!(e.contains("broken.stl"), "{e}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A model is rendered once: the preview is kept in the cache and read from there
/// until the model changes.
#[test]
fn rendered_once() {
    let dir = temp("once");
    let cache = dir.join("cache");
    let stl = dir.join("pyramid.stl");
    std::fs::write(&stl, fmt_export_as_stl::binary_stl(&pyramid())).unwrap();
    let first = preview(&stl, None, Some(&cache)).unwrap();
    let mut kept: Vec<_> = std::fs::read_dir(&cache).unwrap().flatten().collect();
    assert_eq!(kept.len(), 2, "the tile's, and the larger one");
    kept.retain(|f| {
        !f.file_name()
            .to_string_lossy()
            .contains(&format!("-{LARGE}"))
    });
    // the cached picture is what is shown, even when the renderer would now fail
    std::fs::write(kept[0].path(), {
        let mut marked = first.clone();
        marked.put_pixel(0, 0, image::Rgba([1, 2, 3, 255]));
        let mut png = vec![];
        marked
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        png
    })
    .unwrap();
    let again = preview(&stl, None, Some(&cache)).unwrap();
    assert_eq!(again.get_pixel(0, 0).0, [1, 2, 3, 255]);
    // a changed model is rendered again
    let bigger: Vec<_> = pyramid()
        .into_iter()
        .map(|t| t.map(|p| p * 2.0))
        .chain(pyramid())
        .collect();
    std::fs::write(&stl, fmt_export_as_stl::binary_stl(&bigger)).unwrap();
    let changed = preview(&stl, None, Some(&cache)).unwrap();
    assert_eq!(changed.get_pixel(0, 0).0[3], 0);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A picture beside the model (mydesign.png for mydesign.stl) is its preview: the model
/// is not read at all.
#[test]
fn picture_beside_the_model() {
    let dir = temp("beside");
    let stl = dir.join("mydesign.stl");
    std::fs::write(&stl, "not even a model").unwrap();
    let png = dir.join("mydesign.png");
    RgbaImage::from_pixel(400, 200, image::Rgba([10, 200, 30, 255]))
        .save(&png)
        .unwrap();
    let image = preview(&stl, Some(&png), None).unwrap();
    assert!(image.width() <= SIZE && image.height() <= SIZE);
    assert_eq!(image.width(), SIZE, "scaled down to fit, keeping its shape");
    assert_eq!(image.get_pixel(5, 5).0, [10, 200, 30, 255]);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Previews are made off the drawing thread and turn up a frame or so later.
#[test]
fn made_in_the_background() {
    let dir = temp("background");
    let stl = dir.join("pyramid.stl");
    std::fs::write(&stl, fmt_export_as_stl::binary_stl(&pyramid())).unwrap();
    let bad = dir.join("bad.stl");
    std::fs::write(&bad, "nope").unwrap();
    let mut previews = Previews::new(None);
    let ctx = egui::Context::default();
    assert!(matches!(previews.get(&stl, None, 1), Preview::Waiting));
    let _ = previews.get(&bad, None, 1);
    let start = std::time::Instant::now();
    loop {
        previews.update(&ctx);
        let ready = matches!(previews.get(&stl, None, 1), Preview::Ready(_));
        if ready && matches!(previews.get(&bad, None, 1), Preview::Failed(_)) {
            break;
        }
        assert!(start.elapsed().as_secs() < 10, "no preview after 10 s");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A preview already kept is read back on a lane of its own: it comes in even while
/// every thread drawing new previews is busy (here, while there are none at all).
#[test]
fn kept_previews_never_wait_behind_new_ones() {
    let dir = temp("kept-lane");
    let cache = dir.join("cache");
    std::fs::create_dir_all(&cache).unwrap();
    let (kept, new) = (dir.join("kept.stl"), dir.join("new.stl"));
    for model in [&kept, &new] {
        std::fs::write(model, fmt_export_as_stl::binary_stl(&pyramid())).unwrap();
    }
    RgbaImage::new(SIZE, SIZE)
        .save(cache.join(cache_name(7, SIZE)))
        .unwrap();
    // no threads for drawing new previews: only the kept lane can answer
    let mut previews = Previews::sized(Some(cache), SIZE, 10, 0);
    let ctx = egui::Context::default();
    let _ = previews.get(&new, None, 8);
    let start = std::time::Instant::now();
    while !matches!(previews.get(&kept, None, 7), Preview::Ready(_)) {
        previews.update(&ctx);
        assert!(
            start.elapsed().as_secs() < 10,
            "the kept preview never came"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(matches!(previews.get(&new, None, 8), Preview::Waiting));
    drop(previews);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A model changed while the tab is open (its stamp changes) is previewed again, and a
/// preview made from the old file is not shown for the new one.
/// A larger preview is drawn at its own size, not the tile's stretched, and kept apart
/// from the tile's in the cache.
#[test]
fn larger_previews_are_drawn_larger() {
    let dir = temp("larger");
    let cache = dir.join("cache");
    let stl = dir.join("pyramid.stl");
    std::fs::write(&stl, fmt_export_as_stl::binary_stl(&pyramid())).unwrap();
    let small = preview(&stl, None, Some(&cache)).unwrap();
    let large = preview_at(&stl, None, Some(&cache), LARGE).unwrap();
    assert_eq!(small.dimensions(), (SIZE, SIZE));
    assert_eq!(large.dimensions(), (LARGE, LARGE));
    assert_eq!(alpha(&large, LARGE / 2, LARGE / 2), 255);
    assert_eq!(
        std::fs::read_dir(&cache).unwrap().count(),
        2,
        "one of each kept"
    );
    // and read back from the cache at the size asked for
    let again = preview_at(&stl, None, Some(&cache), LARGE).unwrap();
    assert_eq!(again.dimensions(), (LARGE, LARGE));
    let png = dir.join("wide.png");
    image::RgbImage::new(2000, 1000).save(&png).unwrap();
    let picture = preview_at(&stl, Some(&png), None, LARGE).unwrap();
    assert_eq!(picture.dimensions(), (LARGE, LARGE / 2));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Passing the pointer over many tiles doesn't queue a larger preview for each: only
/// the one hovered last is wanted.
#[test]
fn only_the_last_hovered_is_enlarged() {
    let dir = temp("enlarged");
    let mut enlarged = Enlarged::new(None);
    // no worker has started on them yet: all three are still waiting
    let mut waiting = enlarged.previews.jobs.waiting.lock().unwrap();
    waiting.stop = true;
    drop(waiting);
    for name in ["a.stl", "b.stl", "c.stl"] {
        let _ = enlarged.get(&dir.join(name), None, 1);
    }
    assert_eq!(enlarged.asked(), 1);
    assert!(matches!(
        enlarged.get(&dir.join("c.stl"), None, 1),
        Preview::Waiting
    ));
    assert_eq!(
        enlarged.asked(),
        1,
        "asking again for the same one keeps it"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_changed_model_is_previewed_again() {
    let dir = temp("changed");
    let stl = dir.join("pyramid.stl");
    std::fs::write(&stl, fmt_export_as_stl::binary_stl(&pyramid())).unwrap();
    let before = stamp(&stl).unwrap();
    let mut previews = Previews::new(None);
    let ctx = egui::Context::default();
    let start = std::time::Instant::now();
    while !matches!(previews.get(&stl, None, before), Preview::Ready(_)) {
        previews.update(&ctx);
        assert!(start.elapsed().as_secs() < 10, "no preview after 10 s");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let twice: Vec<_> = pyramid().into_iter().chain(pyramid()).collect();
    std::fs::write(&stl, fmt_export_as_stl::binary_stl(&twice)).unwrap();
    let after = stamp(&stl).unwrap();
    assert_ne!(before, after);
    assert!(matches!(previews.get(&stl, None, after), Preview::Waiting));
    // the old preview, coming in late, is not taken for the new file's
    previews
        .send
        .send((stl.clone(), before, Ok(RgbaImage::new(1, 1)), None, SIZE))
        .unwrap();
    previews.forget_waiting();
    let _ = previews.get(&stl, None, after);
    previews.update(&ctx);
    let shown = previews.shown.get(&stl).map(|(s, _)| *s);
    assert_eq!(shown, Some(after));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A pyramid stood up, its base in the X-Z plane and its point towards -Y, as a relief
/// saved standing up is.
fn standing() -> Vec<[DVec3; 3]> {
    pyramid()
        .into_iter()
        .map(|t| t.map(|p| DVec3::new(p.x, -p.z, p.y)))
        .collect()
}

/// A model saved standing up is seen face on: along its thinnest side, from the side
/// with its shape (its point), not from its top edge.
#[test]
fn a_standing_model_is_seen_face_on() {
    let image = shade_triangles(&standing()).unwrap();
    let (q, h) = (SIZE / 4, SIZE / 2);
    // seen from above it would be a thin strip across the middle
    assert_eq!(alpha(&image, h, q), 255, "not just its top edge");
    assert_eq!(alpha(&image, h, SIZE - q), 255);
    // and from the front: lit like the pyramid lying down
    assert!(brightness(&image, q, h) > brightness(&image, SIZE - q, h));
    assert!(brightness(&image, h, q) > brightness(&image, h, SIZE - q));
}

/// A model with a flat back is seen from its front, whichever way it faces.
#[test]
fn seen_from_the_side_with_its_shape() {
    let backwards: Vec<_> = standing()
        .into_iter()
        .map(|t| t.map(|p| DVec3::new(-p.x, -p.y, p.z)))
        .collect();
    let image = shade_triangles(&backwards).unwrap();
    let (q, h) = (SIZE / 4, SIZE / 2);
    assert!(brightness(&image, q, h) > brightness(&image, SIZE - q, h));
    assert!(brightness(&image, h, q) > brightness(&image, h, SIZE - q));
}

/// A preview kept in a shared folder is read from there by the next computer (even
/// with the model gone from it); turned, it is made turned.
#[test]
fn shared_and_turned() {
    let dir = temp("shared");
    let stl = dir.join("pyramid.stl");
    std::fs::write(&stl, fmt_export_as_stl::binary_stl(&pyramid())).unwrap();
    let shared = dir.join("shared");
    let how = How {
        turn: Turn::default(),
        shared: Some(shared.clone()),
    };
    let (first, size) = made(&stl, None, None, SIZE, Some(7), &how);
    let first = first.unwrap();
    assert_eq!(size, Some([10.0, 10.0, 5.0]), "the pyramid's size");
    assert!(sharded(&shared, &cache_name(7, SIZE)).exists());
    assert!(
        shared.join(&cache_name(7, SIZE)[..2]).is_dir(),
        "in its own folder"
    );
    std::fs::remove_file(&stl).unwrap();
    assert_eq!(
        made(&stl, None, None, SIZE, Some(7), &how).0.unwrap(),
        first
    );
    std::fs::write(&stl, fmt_export_as_stl::binary_stl(&pyramid())).unwrap();
    let turned = How {
        turn: Turn::default().turned(1),
        shared: None,
    };
    let image = made(&stl, None, None, SIZE, Some(8), &turned).0.unwrap();
    assert_eq!(image, image::imageops::rotate90(&first));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Previews made before the sidecar always held them come in without being drawn again:
/// one from this computer's own cache is copied in, and one kept flat in the sidecar
/// (before its two-letter folders) is moved into its folder.
#[test]
fn old_previews_move_into_the_sidecar() {
    let dir = temp("move-in");
    let stl = dir.join("pyramid.stl");
    std::fs::write(&stl, fmt_export_as_stl::binary_stl(&pyramid())).unwrap();
    let (cache, shared) = (dir.join("cache"), dir.join("sidecar"));
    let alone = How::default();
    let first = made(&stl, None, Some(&cache), SIZE, Some(9), &alone)
        .0
        .unwrap();
    let name = cache_name(9, SIZE);
    assert!(
        cache.join(&name).is_file(),
        "made into this computer's cache"
    );
    // the model gone: only a preview kept somewhere can be shown
    std::fs::remove_file(&stl).unwrap();
    let how = How {
        turn: Turn::default(),
        shared: Some(shared.clone()),
    };
    let from_cache = made(&stl, None, Some(&cache), SIZE, Some(9), &how).0;
    assert_eq!(from_cache.unwrap(), first);
    assert!(sharded(&shared, &name).is_file(), "copied into the sidecar");
    // one kept flat in the sidecar, from before its folders
    let flat = cache_name(10, SIZE);
    first.save(shared.join(&flat)).unwrap();
    let from_flat = made(&stl, None, None, SIZE, Some(10), &how).0;
    assert_eq!(from_flat.unwrap(), first);
    assert!(sharded(&shared, &flat).is_file(), "moved into its folder");
    assert!(!shared.join(&flat).exists(), "and not left flat");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Previews unused for a long time (their files deleted, moved or changed) are cleared
/// out; ones in use are kept, as reading one marks it used.
#[test]
fn unused_previews_cleared() {
    let dir = temp("prune");
    let cache = dir.join("cache");
    let stl = dir.join("pyramid.stl");
    std::fs::write(&stl, fmt_export_as_stl::binary_stl(&pyramid())).unwrap();
    preview(&stl, None, Some(&cache)).unwrap();
    let old = cache.join("0123456789abcdef.png");
    std::fs::write(&old, "").unwrap();
    let long_ago = std::time::SystemTime::now() - crate::clipart::limits::unused() * 2;
    for f in std::fs::read_dir(&cache).unwrap().flatten() {
        let file = std::fs::File::options().write(true).open(f.path()).unwrap();
        file.set_modified(long_ago).unwrap();
    }
    // the model's preview is used again, the other isn't
    preview(&stl, None, Some(&cache)).unwrap();
    prune(&cache, crate::clipart::limits::unused());
    let left: Vec<_> = std::fs::read_dir(&cache).unwrap().flatten().collect();
    assert_eq!(left.len(), 1);
    assert!(!old.exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Tiles shown larger than their previews were made get sharper ones, cut from the larger
/// preview, in steps of 64 pixels up to [`LARGE`]; the blurred one stays on screen until the
/// sharper is in, so nothing blinks.
#[test]
fn tiles_shown_larger_get_sharper_previews() {
    let dir = temp("sharper");
    let stl = dir.join("pyramid.stl");
    std::fs::write(&stl, fmt_export_as_stl::binary_stl(&pyramid())).unwrap();
    let mut previews = Previews::new(Some(dir.join("cache")));
    let ctx = egui::Context::default();
    let width = |previews: &mut Previews| match previews.get(&stl, None, 1) {
        Preview::Ready(t) => Some(t.size()[0]),
        _ => None,
    };
    let wait_for = |previews: &mut Previews, px: usize| {
        let start = std::time::Instant::now();
        while width(previews) != Some(px) {
            previews.update(&ctx);
            assert!(start.elapsed().as_secs() < 10, "not {px} px after 10 s");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    };
    wait_for(&mut previews, SIZE as usize);
    previews.want(300.0);
    assert_eq!(
        width(&mut previews),
        Some(SIZE as usize),
        "shown until the sharper is in"
    );
    wait_for(&mut previews, 320);
    previews.want(5000.0);
    wait_for(&mut previews, LARGE as usize);
    // smaller tiles again: the sharp one is kept, not made again smaller
    previews.want(10.0);
    previews.update(&ctx);
    assert_eq!(width(&mut previews), Some(LARGE as usize));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// More tiles on screen than previews kept on the graphics card (Options ▸ Advanced): those
/// shown stay, rather than pushing each other out and being read again every frame.
#[test]
fn tiles_on_screen_are_never_let_go() {
    let dir = temp("on-screen");
    let cache = dir.join("cache");
    std::fs::create_dir_all(&cache).unwrap();
    let models: Vec<PathBuf> = (1..=5u64)
        .map(|i| {
            RgbaImage::new(SIZE, SIZE)
                .save(cache.join(cache_name(i, SIZE)))
                .unwrap();
            dir.join(format!("{i}.stl"))
        })
        .collect();
    // two kept, five shown
    let mut previews = Previews::sized(Some(cache), SIZE, 2, 0);
    let ctx = egui::Context::default();
    let frame = |previews: &mut Previews| {
        previews.update(&ctx);
        (models.iter().zip(1u64..))
            .filter(|(m, i)| matches!(previews.get(m, None, *i), Preview::Ready(_)))
            .count()
    };
    let start = std::time::Instant::now();
    while frame(&mut previews) < models.len() {
        assert!(
            start.elapsed().as_secs() < 10,
            "the tiles never all came in"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    for _ in 0..20 {
        assert_eq!(
            frame(&mut previews),
            models.len(),
            "a tile on screen was let go"
        );
    }
    // scrolled away (none shown for a frame): down to the two kept again
    previews.update(&ctx);
    previews.update(&ctx);
    assert_eq!(previews.ready(), 2);
    drop(previews);
    let _ = std::fs::remove_dir_all(&dir);
}
