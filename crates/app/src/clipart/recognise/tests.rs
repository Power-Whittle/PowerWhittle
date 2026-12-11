use super::*;
#[cfg(unix)]
use crate::clipart::Entry;
#[cfg(unix)]
use crate::clipart::tests::{folder, importable};

/// A stand-in for the add-on's program: every picture is an eagle, "bird" looks like
/// every picture and anything else like none.
#[cfg(unix)]
fn stand_in(dir: &Path) -> PathBuf {
    use std::os::unix::fs::PermissionsExt as _;
    let program = dir.join("adv-lib-tag.sh");
    std::fs::write(
        &program,
        r#"#!/bin/sh
echo '{"ready":true,"picture_size":32,"vector_length":2,"scale":10,"bias":-5,"threshold":0.5}'
while read verb rest; do
  case "$verb" in
    picture) [ -f "$rest" ] && echo '{"vector":[1,0],"tags":[{"tag":"eagle","score":0.9}]}' \
               || echo '{"error":"no picture"}' ;;
    text) if [ "$rest" = "bird" ]; then echo '{"vector":[1,0]}'; else echo '{"vector":[0,1]}'; fi ;;
    quit) exit 0 ;;
  esac
done
"#,
    )
    .unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    program
}

/// With the add-on there, each picture is looked at once and its tags suggested; a search
/// finds files whose pictures look like the words, marked so, after those matching by
/// name; Retag looks again.
#[cfg(unix)]
#[test]
fn pictures_are_tagged_and_found_by_meaning() {
    let dir = folder("recognise");
    let library = dir.join("library");
    std::fs::create_dir_all(&library).unwrap();
    let (one, two) = (library.join("0001.png"), library.join("0002 bird.png"));
    image::RgbaImage::from_pixel(8, 8, image::Rgba([200, 10, 10, 255]))
        .save(&one)
        .unwrap();
    image::RgbaImage::from_pixel(8, 8, image::Rgba([10, 200, 10, 255]))
        .save(&two)
        .unwrap();
    let png = importable(&["png"]);
    let mut clipart = Clipart {
        folders: vec![library.clone()],
        recognition: Recognition::with_program(stand_in(&dir), dir.join("previews")),
        ..Clipart::default()
    };
    clipart.read_now(&png);
    let ctx = egui::Context::default();
    let shown = |clipart: &mut Clipart, search: &str| -> Vec<String> {
        clipart.follow_tagging(&ctx, &png);
        clipart.search = search.into();
        let (_, _, listing) = clipart.listing.take().unwrap();
        let here: Vec<&Entry> = listing.entries.iter().collect();
        let (shown, _, _) = clipart.shown(&ctx, &here);
        let names = shown.iter().map(|e| super::super::name(&e.file)).collect();
        clipart.listing = Some((vec![], Instant::now(), listing));
        names
    };
    let started = Instant::now();
    while clipart.index.pictured_of(&two).is_none() && started.elapsed().as_secs() < 20 {
        shown(&mut clipart, "");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(clipart.suggested(&one), ["eagle"]);
    // "bird" matches the second by name, the first by its picture, shown after it
    let started = Instant::now();
    let mut found = shown(&mut clipart, "bird");
    while found.len() < 2 && started.elapsed().as_secs() < 20 {
        std::thread::sleep(Duration::from_millis(20));
        found = shown(&mut clipart, "bird");
    }
    assert_eq!(found, ["0002 bird.png", "0001.png"]);
    assert!(clipart.recognition.looks_like.contains(&one));
    assert!(!clipart.recognition.looks_like.contains(&two));
    // nothing looks like a cat
    let started = Instant::now();
    let mut found = shown(&mut clipart, "cat");
    while started.elapsed() < Duration::from_millis(500) {
        std::thread::sleep(Duration::from_millis(20));
        found = shown(&mut clipart, "cat");
    }
    assert_eq!(found, [] as [String; 0]);
    // Retag: looked at again
    clipart
        .index
        .forget_pictured(std::slice::from_ref(&one))
        .unwrap();
    assert_eq!(clipart.suggested(&one), [] as [String; 0]);
    let started = Instant::now();
    while clipart.index.pictured_of(&one).is_none() && started.elapsed().as_secs() < 20 {
        shown(&mut clipart, "");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(clipart.suggested(&one), ["eagle"]);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Tagging goes on with the Library closed: once a frame takes in what was answered and
/// asks for the rest of the whole Library, the program works through it with no frames
/// meanwhile (a minimised window draws none), and the status bar's count follows.
#[cfg(unix)]
#[test]
fn tagging_goes_on_with_the_library_closed() {
    let dir = folder("recognise-closed");
    let library = dir.join("library");
    std::fs::create_dir_all(library.join("inner")).unwrap();
    let files = [
        library.join("0001.png"),
        library.join("inner").join("0002.png"),
        library.join("inner").join("0003.png"),
        library.join("inner").join("0004.png"),
        library.join("inner").join("0005.png"),
    ];
    for (i, file) in files.iter().enumerate() {
        let shade = u8::try_from(i * 40).unwrap();
        image::RgbaImage::from_pixel(8, 8, image::Rgba([shade, 10, 10, 255]))
            .save(file)
            .unwrap();
    }
    let png = importable(&["png"]);
    let mut clipart = Clipart {
        folders: vec![library.clone()],
        // looking in one folder doesn't limit tagging to it
        open: Some(library.join("inner")),
        recognition: Recognition::with_program(stand_in(&dir), dir.join("previews")),
        ..Clipart::default()
    };
    let ctx = egui::Context::default();
    // the Library has never been shown: the frames list it and send every picture
    let started = Instant::now();
    while clipart.recognition.asked.len() < files.len() && started.elapsed().as_secs() < 20 {
        clipart.follow_tagging(&ctx, &png);
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(clipart.recognition.asked.len(), files.len());
    assert!(
        clipart
            .tagging()
            .is_some_and(|(_, total)| total == files.len())
    );
    // no frames while the program works through them all
    std::thread::sleep(Duration::from_secs(3));
    clipart.follow_tagging(&ctx, &png);
    for file in &files {
        // (with "inner", from the folder's name, for those in it)
        assert!(
            clipart.suggested(file).contains(&"eagle".to_owned()),
            "{}",
            file.display()
        );
    }
    assert_eq!(clipart.tagging(), None);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// How likely a match is follows the model's scale and bias; requests are one line.
#[test]
fn likelihood_follows_scale_and_bias() {
    let ready = Ready {
        picture_size: 384,
        scale: 10.0,
        bias: -5.0,
        threshold: 0.5,
    };
    assert!(ready.likelihood(&[1.0, 0.0], &[1.0, 0.0]) > 0.99);
    assert!(ready.likelihood(&[0.0, 1.0], &[1.0, 0.0]) < 0.01);
    assert_eq!(one_line("a\nb   c"), "a b c");
}

/// A picture the add-on can't look at is asked about once, not again at every scan (the
/// status bar's count went round and round): the count ends.
#[cfg(unix)]
#[test]
fn a_picture_it_cannot_read_is_asked_about_once() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = folder("recognise-unreadable");
    let library = dir.join("library");
    std::fs::create_dir_all(&library).unwrap();
    let file = library.join("0001.png");
    image::RgbaImage::from_pixel(8, 8, image::Rgba([200, 10, 10, 255]))
        .save(&file)
        .unwrap();
    let asked = dir.join("asked");
    let program = dir.join("adv-lib-tag.sh");
    std::fs::write(
        &program,
        format!(
            r#"#!/bin/sh
echo '{{"ready":true,"picture_size":32,"vector_length":2,"scale":10,"bias":-5,"threshold":0.5}}'
while read verb rest; do
  case "$verb" in
    picture) echo x >> '{}'; echo '{{"error":"can not read it"}}' ;;
    quit) exit 0 ;;
  esac
done
"#,
            asked.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    let png = importable(&["png"]);
    let mut clipart = Clipart {
        folders: vec![library.clone()],
        recognition: Recognition::with_program(program, dir.join("previews")),
        ..Clipart::default()
    };
    let ctx = egui::Context::default();
    // several scans (one a second)
    let started = Instant::now();
    while started.elapsed() < SCAN_EVERY * 4 {
        clipart.follow_tagging(&ctx, &png);
        std::thread::sleep(Duration::from_millis(50));
    }
    let times = std::fs::read_to_string(&asked)
        .unwrap_or_default()
        .lines()
        .count();
    assert_eq!(times, 1, "asked about {times} times");
    assert_eq!(clipart.tagging(), None);
    std::fs::remove_dir_all(&dir).unwrap();
}
