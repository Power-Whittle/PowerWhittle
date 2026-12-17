//! The finished picture: the cleaned light toned down into the screen's range, laid over the
//! background (or left see-through), and saved as a PNG.

use crate::look::Background;

/// A picture ready to show or save: `width` x `height` pixels, row by row from the top, each
/// red, green, blue and alpha in sRGB, alpha straight (the colour is never darkened by it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    /// Stopped (or out of samples) before the grain was under the target.
    pub unfinished: bool,
}

/// Linear light into 0..1 the way film takes it: highlights roll off instead of clipping
/// (a fit of the usual filmic curve).
pub fn tone(x: f32) -> f32 {
    let x = x.max(0.0);
    ((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14)).clamp(0.0, 1.0)
}

/// A linear 0..1 value as sRGB 0..1.
pub fn srgb(x: f32) -> f32 {
    if x <= 0.003_130_8 {
        x * 12.92
    } else {
        1.055 * x.powf(1.0 / 2.4) - 0.055
    }
}

/// An sRGB byte as linear 0..1.
pub fn linear(byte: u8) -> f32 {
    let x = f32::from(byte) / 255.0;
    if x <= 0.040_45 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a 0..1 value as a byte"
)]
fn byte(x: f32) -> u8 {
    (x.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// The picture from each pixel's cleaned light (linear, of the material it shows) and how
/// much of it shows material (`coverage`, 0..1), toned and laid over `background`.
#[expect(clippy::cast_precision_loss, reason = "pixel rows")]
pub fn compose(
    width: u32,
    height: u32,
    light: &[[f32; 3]],
    coverage: &[f32],
    background: Background,
    exposure: f32,
) -> Picture {
    let mut rgba = Vec::with_capacity(light.len() * 4);
    for (i, (c, &a)) in light.iter().zip(coverage).enumerate() {
        let a = a.clamp(0.0, 1.0);
        let toned = c.map(|v| tone(v * exposure));
        let row = (i / width.max(1) as usize) as f32 / (height.max(2) - 1) as f32;
        match background.colour_at(row) {
            // see-through: the colour as it is, its coverage the alpha
            None => {
                rgba.extend(toned.map(|v| byte(srgb(v))));
                rgba.push(byte(a));
            }
            Some(behind) => {
                let behind = behind.map(linear);
                for k in 0..3 {
                    rgba.push(byte(srgb(toned[k] * a + behind[k] * (1.0 - a))));
                }
                rgba.push(255);
            }
        }
    }
    Picture {
        width,
        height,
        rgba,
        unfinished: false,
    }
}

impl Picture {
    /// The picture as a PNG file's bytes: RGBA, 8 bits, straight alpha.
    pub fn png(&self) -> Result<Vec<u8>, String> {
        let mut bytes = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut bytes, self.width, self.height);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
            let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
            writer
                .write_image_data(&self.rgba)
                .map_err(|e| e.to_string())?;
        }
        Ok(bytes)
    }

    /// A picture read back from a PNG this made (a turntable frame, for its GIF).
    ///
    /// # Errors
    /// The bytes are not an 8-bit RGBA PNG.
    pub fn from_png(bytes: &[u8]) -> Result<Self, String> {
        let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
            .read_info()
            .map_err(|e| e.to_string())?;
        let size = reader
            .output_buffer_size()
            .ok_or_else(|| "too big a PNG".to_owned())?;
        let mut rgba = vec![0; size];
        let info = reader.next_frame(&mut rgba).map_err(|e| e.to_string())?;
        if (info.color_type, info.bit_depth) != (png::ColorType::Rgba, png::BitDepth::Eight) {
            return Err(format!(
                "a {:?} {:?}-bit PNG, not 8-bit RGBA",
                info.color_type, info.bit_depth
            ));
        }
        rgba.truncate(info.buffer_size());
        Ok(Self {
            width: info.width,
            height: info.height,
            rgba,
            unfinished: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(bytes: &[u8]) -> (png::OutputInfo, Vec<u8>) {
        let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
            .read_info()
            .expect("a png");
        let mut buf = vec![0; reader.output_buffer_size().expect("a size")];
        let info = reader.next_frame(&mut buf).expect("a frame");
        buf.truncate(info.buffer_size());
        (info, buf)
    }

    #[test]
    fn see_through_keeps_coverage_as_alpha_and_the_colour_undarkened() {
        // material, an edge half covered, and nothing
        let light = [[0.5; 3], [0.5; 3], [0.0; 3]];
        let p = compose(3, 1, &light, &[1.0, 0.5, 0.0], Background::Transparent, 1.0);
        let (info, rgba) = read(&p.png().expect("saved"));
        assert_eq!((info.width, info.height), (3, 1));
        assert_eq!(info.color_type, png::ColorType::Rgba);
        let alpha: Vec<u8> = rgba.iter().skip(3).step_by(4).copied().collect();
        assert_eq!(alpha, vec![255, 128, 0]);
        // straight alpha: the half-covered pixel is as bright as the covered one
        assert_eq!(rgba[0..3], rgba[4..7]);
    }

    #[test]
    fn a_saved_picture_reads_back_as_it_was() {
        let light = [[0.5; 3], [0.2; 3], [0.0; 3]];
        let p = compose(3, 1, &light, &[1.0, 0.5, 0.0], Background::Transparent, 1.0);
        let back = Picture::from_png(&p.png().unwrap()).unwrap();
        assert_eq!(back, p);
        assert!(Picture::from_png(b"not a png").is_err());
    }

    #[test]
    fn a_plain_background_fills_what_the_material_does_not_cover() {
        let light = [[0.0; 3], [0.0; 3]];
        let p = compose(
            2,
            1,
            &light,
            &[0.0, 0.0],
            Background::Plain([10, 200, 30]),
            1.0,
        );
        assert_eq!(p.rgba, vec![10, 200, 30, 255, 10, 200, 30, 255]);
    }

    #[test]
    fn a_gradient_runs_from_its_top_colour_to_its_bottom() {
        let light = [[0.0; 3]; 3];
        let p = compose(
            1,
            3,
            &light,
            &[0.0; 3],
            Background::Gradient([255, 255, 255], [0, 0, 0]),
            1.0,
        );
        assert_eq!(p.rgba[0..3], [255, 255, 255]);
        assert_eq!(p.rgba[8..11], [0, 0, 0]);
        assert!(p.rgba[4] > 0 && p.rgba[4] < 255);
    }

    #[test]
    fn highlights_roll_off_rather_than_clip() {
        assert_eq!(tone(0.0), 0.0);
        assert!(tone(1.0) < tone(4.0) && tone(4.0) < 1.0);
        assert!((srgb(linear(77)) * 255.0 - 77.0).abs() < 0.5);
    }
}
