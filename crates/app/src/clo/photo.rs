//! A sheet's photo and its areas on screen: loading a photo (made small and kept as JPEG), the
//! photo laid on the sheet the way it is fitted, and the areas drawn over it: scrap hatched red,
//! keep outlined green.

// the geometry reads best in its own letters: x, y on the sheet, u, v on the photo
#![allow(clippy::many_single_char_names)]

use base64::Engine as _;
use eframe::egui;
use powerwhittle_core::cut_list::{Area, AreaKind, SheetPhoto};

/// The longest side a photo is kept at, pixels: plenty to see a knot by, small in the job.
pub const LONGEST_SIDE: u32 = 2000;
/// How fine the photo is kept, out of 100.
const QUALITY: u8 = 85;

/// A photo from a picture file's bytes, turned upright the way the camera said, made at most
/// [`LONGEST_SIDE`] long and kept as JPEG.
pub fn load(bytes: &[u8]) -> Result<SheetPhoto, String> {
    use image::ImageDecoder as _;
    let reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut decoder = reader.into_decoder().map_err(|e| e.to_string())?;
    let orientation = decoder.orientation().ok();
    let mut picture = image::DynamicImage::from_decoder(decoder).map_err(|e| e.to_string())?;
    if let Some(o) = orientation {
        picture.apply_orientation(o);
    }
    if picture.width().max(picture.height()) > LONGEST_SIDE {
        picture = picture.resize(
            LONGEST_SIDE,
            LONGEST_SIDE,
            image::imageops::FilterType::Triangle,
        );
    }
    let rgb = picture.to_rgb8();
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, QUALITY)
        .encode_image(&rgb)
        .map_err(|e| e.to_string())?;
    Ok(SheetPhoto {
        jpeg: base64::engine::general_purpose::STANDARD.encode(jpeg),
        pixels: [rgb.width(), rgb.height()],
        ..SheetPhoto::default()
    })
}

/// A photo's texture, kept with what tells that photo apart.
type Kept = ((usize, String, String), egui::TextureHandle);

/// The photo as a texture, made once and kept while the photo stays the same.
pub fn texture(ctx: &egui::Context, key: &str, photo: &SheetPhoto) -> Option<egui::TextureHandle> {
    // the start, end and length tell one photo from another without reading all of it
    let j = &photo.jpeg;
    let mark = (
        j.len(),
        j.get(..64).unwrap_or(j).to_owned(),
        j.get(j.len().saturating_sub(64)..).unwrap_or(j).to_owned(),
    );
    let id = egui::Id::unique(("clo-photo", key));
    if let Some((m, t)) = ctx.data(|d| d.get_temp::<Kept>(id))
        && m == mark
    {
        return Some(t);
    }
    let bytes = base64::engine::general_purpose::STANDARD.decode(j).ok()?;
    let rgba = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    let picture = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
    let t = ctx.load_texture(
        format!("clo-photo-{key}"),
        picture,
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|d| d.insert_temp::<Kept>(id, (mark, t.clone())));
    Some(t)
}

/// Lays the photo over a `length` × `width` sheet as it is fitted; `to_screen` places a point
/// of the sheet, mm.
pub fn paint_photo(
    painter: &egui::Painter,
    texture: &egui::TextureHandle,
    photo: &SheetPhoto,
    (length, width): (f64, f64),
    to_screen: impl Fn(f64, f64) -> egui::Pos2,
) {
    const STEPS: u32 = 16;
    let h = photo.sheet_to_photo(length, width);
    let colour = egui::Color32::from_white_alpha(alpha(photo.opacity));
    let mut mesh = egui::Mesh::with_texture(texture.id());
    for j in 0..=STEPS {
        for i in 0..=STEPS {
            let x = length * f64::from(i) / f64::from(STEPS);
            let y = width * f64::from(j) / f64::from(STEPS);
            let (u, v) = h.apply(x, y);
            let (sx, sy) = photo.adjusted(length, width, x, y);
            mesh.vertices.push(egui::epaint::Vertex {
                pos: to_screen(sx, sy),
                uv: egui::pos2(super::diagram::pt(u), super::diagram::pt(v)),
                color: colour,
            });
        }
    }
    let row = STEPS + 1;
    for j in 0..STEPS {
        for i in 0..STEPS {
            let a = j * row + i;
            mesh.add_triangle(a, a + 1, a + row + 1);
            mesh.add_triangle(a, a + row + 1, a + row);
        }
    }
    painter.add(mesh);
}

/// 0 to 1 as 0 to 255.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn alpha(share: f64) -> u8 {
    (share.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// Scrap's red and keep's green.
pub fn colour(kind: AreaKind) -> egui::Color32 {
    match kind {
        AreaKind::Scrap => egui::Color32::from_rgb(220, 40, 40),
        AreaKind::Keep => egui::Color32::from_rgb(30, 160, 60),
    }
}

/// A slab's edge colour: a dark brown.
pub const EDGE: egui::Color32 = egui::Color32::from_rgb(107, 63, 29);

/// Draws a slab's edge (sheet mm) as a heavy brown line; nothing for a sheet.
pub fn paint_edge(
    painter: &egui::Painter,
    outline: &[[f64; 2]],
    to_screen: impl Fn(f64, f64) -> egui::Pos2,
) {
    if outline.len() < 3 {
        return;
    }
    let points = outline.iter().map(|[x, y]| to_screen(*x, *y)).collect();
    painter.add(egui::Shape::closed_line(points, (2.5, EDGE)));
}

/// Draws the areas: scrap hatched red, keep outlined green, `selected` thicker. `scale` is
/// screen points per mm.
pub fn paint_areas(
    painter: &egui::Painter,
    areas: &[Area],
    scale: f32,
    selected: Option<usize>,
    to_screen: impl Fn(f64, f64) -> egui::Pos2,
) {
    for (i, a) in areas.iter().enumerate() {
        let c = colour(a.kind);
        let thick = if selected == Some(i) { 2.5 } else { 1.5 };
        let outline: Vec<_> = a
            .outline(48)
            .into_iter()
            .map(|(x, y)| to_screen(x, y))
            .collect();
        if a.kind == AreaKind::Scrap {
            let spacing = f64::from(6.0 / scale.max(0.0001));
            for [(x0, y0), (x1, y1)] in a.hatch(spacing) {
                painter.line_segment([to_screen(x0, y0), to_screen(x1, y1)], (1.0, c));
            }
        }
        painter.add(egui::Shape::closed_line(outline, (thick, c)));
        if !a.label.is_empty() {
            painter.text(
                to_screen(a.x, a.y),
                egui::Align2::CENTER_CENTER,
                &a.label,
                egui::FontId::proportional(11.0),
                c,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_big_photo_is_kept_small_as_jpeg() {
        let big = image::RgbImage::from_pixel(3000, 1500, image::Rgb([120, 90, 60]));
        let mut png = Vec::new();
        image::DynamicImage::ImageRgb8(big)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let photo = load(&png).unwrap();
        assert_eq!(photo.pixels, [2000, 1000]);
        let jpeg = base64::engine::general_purpose::STANDARD
            .decode(&photo.jpeg)
            .unwrap();
        assert_eq!(
            image::guess_format(&jpeg).unwrap(),
            image::ImageFormat::Jpeg
        );
        assert!(load(b"not a picture").is_err());
    }
}
