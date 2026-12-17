//! The turntable as a looping GIF. A GIF has 256 colours, so one set is picked for the whole
//! turntable from frames spread through it ([`crate::turntable::sampled`]): each frame uses
//! the same colours, so nothing shifts colour from one frame to the next. A see-through
//! background keeps one of them for see-through (a GIF's pixel is either clear or not).

use crate::picture::Picture;
use color_quant::NeuQuant;

/// How closely the colours are picked: 1 looks at every pixel given, 30 at a few; 10 is the
/// usual balance.
const CARE: i32 = 10;
/// Pixels looked at to pick the colours, at most: enough for a smooth gradient.
const MOST_SAMPLED: usize = 1 << 20;
/// Alpha under this is see-through in the GIF.
const CLEAR: u8 = 128;

/// The colours every frame of a GIF is drawn in.
pub struct Palette {
    quant: NeuQuant,
    /// The index kept for see-through, if any frame has see-through pixels.
    clear: Option<u8>,
}

impl Palette {
    /// The colours that best fit `pictures` (frames spread through the turntable).
    pub fn of(pictures: &[&Picture]) -> Self {
        let total: usize = pictures.iter().map(|p| p.rgba.len() / 4).sum();
        let every = total.div_ceil(MOST_SAMPLED).max(1);
        let mut opaque = Vec::with_capacity(total / every * 4 + 4);
        let mut clear = false;
        for picture in pictures {
            for pixel in picture.rgba.as_chunks::<4>().0.iter().step_by(every) {
                if pixel[3] < CLEAR {
                    clear = true;
                } else {
                    opaque.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
                }
            }
        }
        if opaque.is_empty() {
            opaque.extend_from_slice(&[0, 0, 0, 255]);
        }
        let colours = if clear { 255 } else { 256 };
        Self {
            quant: NeuQuant::new(CARE, colours, &opaque),
            clear: clear.then_some(255),
        }
    }

    /// The palette as a GIF keeps it: red, green and blue of each colour, 256 of them.
    pub fn rgb(&self) -> Vec<u8> {
        let mut rgb = self.quant.color_map_rgb();
        rgb.resize(256 * 3, 0);
        rgb
    }

    /// The index kept for see-through, if any.
    pub fn clear(&self) -> Option<u8> {
        self.clear
    }

    /// `picture`'s pixels as indices into the palette.
    pub fn indices(&self, picture: &Picture) -> Vec<u8> {
        picture
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| match self.clear {
                Some(clear) if p[3] < CLEAR => clear,
                _ => u8::try_from(self.quant.index_of(&[p[0], p[1], p[2], 255])).unwrap_or(0),
            })
            .collect()
    }
}

/// Writes `frames` (each `width` x `height`) as a GIF that loops for ever, each frame
/// `delay` hundredths of a second, in `palette`'s colours. Gives how many frames went in.
///
/// # Errors
/// A frame could not be had, or the GIF could not be written.
pub fn write<W: std::io::Write>(
    out: W,
    (width, height): (u32, u32),
    palette: &Palette,
    frames: impl IntoIterator<Item = Result<Picture, String>>,
    delay: u16,
) -> Result<usize, String> {
    let too_big = |_| format!("a GIF is at most 65535 pixels across, not {width} x {height}");
    let (w, h) = (
        u16::try_from(width).map_err(too_big)?,
        u16::try_from(height).map_err(too_big)?,
    );
    let mut encoder = gif::Encoder::new(out, w, h, &palette.rgb()).map_err(|e| e.to_string())?;
    encoder
        .set_repeat(gif::Repeat::Infinite)
        .map_err(|e| e.to_string())?;
    let mut written = 0;
    for frame in frames {
        let picture = frame?;
        if (picture.width, picture.height) != (width, height) {
            return Err(format!(
                "frame {} is {} x {}, not {width} x {height}",
                written + 1,
                picture.width,
                picture.height
            ));
        }
        let frame = gif::Frame {
            width: w,
            height: h,
            delay,
            transparent: palette.clear(),
            // a see-through frame is drawn on a cleared picture, not over the last one
            dispose: gif::DisposalMethod::Background,
            buffer: palette.indices(&picture).into(),
            ..gif::Frame::default()
        };
        encoder.write_frame(&frame).map_err(|e| e.to_string())?;
        written += 1;
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `w` x `h` picture: a left-to-right grey ramp, shifted by `shift`, see-through on its
    /// top row when `clear`.
    fn ramp(w: u32, h: u32, shift: u8, clear: bool) -> Picture {
        let mut rgba = vec![];
        for y in 0..h {
            for x in 0..w {
                let v = u8::try_from(x * 255 / (w - 1))
                    .unwrap()
                    .saturating_add(shift);
                let a = if clear && y == 0 { 0 } else { 255 };
                rgba.extend_from_slice(&[v, v / 2, 255 - v, a]);
            }
        }
        Picture {
            width: w,
            height: h,
            rgba,
            unfinished: false,
        }
    }

    fn decoded(bytes: &[u8]) -> (Vec<u8>, Vec<gif::Frame<'static>>, gif::Repeat) {
        let mut options = gif::DecodeOptions::new();
        options.set_color_output(gif::ColorOutput::Indexed);
        let mut decoder = options.read_info(bytes).unwrap();
        let global = decoder.global_palette().unwrap().to_vec();
        let mut frames = vec![];
        while let Some(frame) = decoder.read_next_frame().unwrap() {
            frames.push(frame.clone());
        }
        (global, frames, decoder.repeat())
    }

    #[test]
    fn every_frame_uses_the_one_palette_and_the_gif_loops_for_ever() {
        // the first and last frames alike, the middle one brighter
        let frames: Vec<Picture> = [0, 40, 0].map(|k| ramp(32, 8, k, false)).to_vec();
        let picked: Vec<&Picture> = frames.iter().collect();
        let palette = Palette::of(&picked);
        let mut bytes = vec![];
        let n = write(
            &mut bytes,
            (32, 8),
            &palette,
            frames.iter().cloned().map(Ok),
            7,
        )
        .unwrap();
        assert_eq!(n, 3);
        let (global, decoded, repeat) = decoded(&bytes);
        assert_eq!(global, palette.rgb(), "one palette for the whole GIF");
        assert_eq!(decoded.len(), 3);
        assert!(
            decoded.iter().all(|f| f.palette.is_none()),
            "no frame its own"
        );
        assert!(decoded.iter().all(|f| f.delay == 7));
        assert_eq!(repeat, gif::Repeat::Infinite);
        // a frame drawn the same comes out the same: its colours did not move
        let a = &decoded[0].buffer;
        assert_eq!(a, &decoded[2].buffer);
        assert_ne!(a, &decoded[1].buffer);
        // and colours come out close to what was drawn
        let rgb = palette.rgb();
        let i = usize::from(a[31]) * 3;
        assert!(rgb[i].abs_diff(255) <= 12 && rgb[i + 2].abs_diff(0) <= 12);
    }

    #[test]
    fn a_see_through_background_stays_see_through() {
        let frame = ramp(16, 4, 0, true);
        let palette = Palette::of(&[&frame]);
        let clear = palette.clear().expect("a see-through index");
        let indices = palette.indices(&frame);
        assert!(indices[..16].iter().all(|&i| i == clear), "the top row");
        assert!(indices[16..].iter().all(|&i| i != clear), "the rest");
        let mut bytes = vec![];
        write(&mut bytes, (16, 4), &palette, [Ok(frame)], 4).unwrap();
        let (_, decoded, _) = decoded(&bytes);
        assert_eq!(decoded[0].transparent, Some(clear));
        assert_eq!(decoded[0].dispose, gif::DisposalMethod::Background);
    }

    #[test]
    fn a_frame_of_another_size_is_refused() {
        let palette = Palette::of(&[&ramp(8, 8, 0, false)]);
        let mut bytes = vec![];
        let got = write(
            &mut bytes,
            (8, 8),
            &palette,
            [Ok(ramp(8, 8, 0, false)), Ok(ramp(9, 8, 0, false))],
            4,
        );
        assert!(got.unwrap_err().contains("frame 2"));
    }
}
