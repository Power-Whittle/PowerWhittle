//! What the picture looks like: the material and its finish, the light, the background and
//! the picture's size. Plain data; the window names each one in Fluent.

/// What the job is made of, as Final Rendering draws it: the woods with their grain, and the
/// plain materials in their own colours.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stock {
    #[default]
    Pine,
    Maple,
    BirchPlywood,
    Oak,
    Cedar,
    Cherry,
    Mahogany,
    Walnut,
    Mdf,
    HduFoam,
    PlasticWhite,
    AcrylicBlack,
    Aluminium,
    Brass,
    /// A solid colour of the job's own, sRGB: drawn plain.
    Custom([u8; 3]),
}

/// How light leaves a stock's surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Grain, and a finish of the user's choosing.
    Wood,
    /// Even and matt (MDF, foam).
    Plain,
    /// Even with a soft shine (plastics).
    Plastic,
    /// Its own colour in its reflections (aluminium, brass).
    Metal,
}

impl Stock {
    pub const ALL: [Self; 14] = [
        Self::Pine,
        Self::Maple,
        Self::BirchPlywood,
        Self::Oak,
        Self::Cedar,
        Self::Cherry,
        Self::Mahogany,
        Self::Walnut,
        Self::Mdf,
        Self::HduFoam,
        Self::PlasticWhite,
        Self::AcrylicBlack,
        Self::Aluminium,
        Self::Brass,
    ];

    /// Its colour, sRGB: the 3D view's for the same material.
    pub fn colour(self) -> [u8; 3] {
        match self {
            Self::Pine => [214, 160, 102],
            Self::Maple => [238, 212, 168],
            Self::BirchPlywood => [226, 198, 152],
            Self::Oak => [190, 142, 88],
            Self::Cedar => [186, 110, 70],
            Self::Cherry => [168, 92, 58],
            Self::Mahogany => [126, 62, 44],
            Self::Walnut => [98, 68, 46],
            Self::Mdf => [172, 136, 96],
            Self::HduFoam => [214, 204, 182],
            Self::PlasticWhite => [236, 236, 230],
            Self::AcrylicBlack => [38, 38, 42],
            Self::Aluminium => [192, 196, 202],
            Self::Brass => [198, 166, 90],
            Self::Custom(rgb) => rgb,
        }
    }

    /// A wood's grain: its lines' spacing (mm) and how much darker they are; the 3D view's.
    pub fn grain(self) -> Option<(f64, f32)> {
        match self {
            Self::Pine => Some((6.0, 0.28)),
            Self::Maple => Some((3.0, 0.12)),
            Self::BirchPlywood => Some((5.0, 0.15)),
            Self::Oak => Some((4.0, 0.3)),
            Self::Cedar => Some((5.0, 0.3)),
            Self::Cherry => Some((3.5, 0.18)),
            Self::Mahogany => Some((4.0, 0.2)),
            Self::Walnut => Some((4.0, 0.25)),
            _ => None,
        }
    }

    pub fn kind(self) -> Kind {
        match self {
            Self::Mdf | Self::HduFoam => Kind::Plain,
            Self::PlasticWhite | Self::AcrylicBlack => Kind::Plastic,
            Self::Aluminium | Self::Brass => Kind::Metal,
            _ if self.grain().is_some() => Kind::Wood,
            _ => Kind::Plain,
        }
    }
}

/// What a wood is finished with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Finish {
    /// Bare, as it comes off the machine: pale and dry.
    Raw,
    /// Oiled: deeper colour, a soft sheen.
    Oil,
    /// A satin varnish: the wood's own colour with a gentle shine.
    #[default]
    Satin,
}

/// How a surface reflects: its share of mirror-like reflection, how tight that is (a
/// power: higher is glossier), and how its colour is deepened (a power on each channel,
/// then a scale).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shine {
    pub specular: f32,
    pub gloss: f32,
    pub deepen: f32,
    pub scale: f32,
}

impl Finish {
    pub const ALL: [Self; 3] = [Self::Raw, Self::Oil, Self::Satin];
}

/// How `stock` reflects, finished with `finish` (a wood's only).
pub fn shine(stock: Stock, finish: Finish) -> Shine {
    match (stock.kind(), finish) {
        (Kind::Wood, Finish::Raw) => Shine {
            specular: 0.0,
            gloss: 1.0,
            deepen: 0.95,
            scale: 1.03,
        },
        (Kind::Wood, Finish::Oil) => Shine {
            specular: 0.06,
            gloss: 40.0,
            deepen: 1.25,
            scale: 0.92,
        },
        (Kind::Wood, Finish::Satin) => Shine {
            specular: 0.04,
            gloss: 18.0,
            deepen: 1.08,
            scale: 0.98,
        },
        (Kind::Plain, _) => Shine {
            specular: 0.0,
            gloss: 1.0,
            deepen: 1.0,
            scale: 1.0,
        },
        (Kind::Plastic, _) => Shine {
            specular: 0.08,
            gloss: 120.0,
            deepen: 1.0,
            scale: 1.0,
        },
        (Kind::Metal, _) => Shine {
            specular: 0.85,
            gloss: 30.0,
            deepen: 1.0,
            scale: 1.0,
        },
    }
}

/// A named setup of lights.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lighting {
    /// A lamp over the bench from the upper left, a dim room round it.
    #[default]
    Workshop,
    /// A big bright sky and a soft sun high up: gentle shadows.
    SoftDaylight,
    /// A low, hard light skimming across: every bump of a relief shows.
    RakingLight,
}

/// Where the light comes from and how strong each part is, linear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    /// Round from +x towards +y, degrees: 135 is from the upper left of the plan.
    pub azimuth: f64,
    /// Up from level, degrees.
    pub elevation: f64,
    /// How wide the sun (or lamp) looks, degrees across its radius: wider, softer shadows.
    pub size: f64,
    pub sun: [f32; 3],
    /// The sky straight up and at the horizon.
    pub zenith: [f32; 3],
    pub horizon: [f32; 3],
}

impl Lighting {
    pub const ALL: [Self; 3] = [Self::Workshop, Self::SoftDaylight, Self::RakingLight];

    /// Its lights; the sun's direction is where the handle starts.
    pub fn light(self) -> Light {
        match self {
            Self::Workshop => Light {
                azimuth: 135.0,
                elevation: 50.0,
                size: 6.0,
                sun: [2.4, 2.2, 1.95],
                zenith: [0.42, 0.42, 0.44],
                horizon: [0.32, 0.3, 0.28],
            },
            Self::SoftDaylight => Light {
                azimuth: 120.0,
                elevation: 65.0,
                size: 14.0,
                sun: [1.6, 1.55, 1.45],
                zenith: [0.55, 0.65, 0.85],
                horizon: [0.8, 0.82, 0.85],
            },
            Self::RakingLight => Light {
                azimuth: 160.0,
                elevation: 14.0,
                size: 2.0,
                sun: [3.4, 3.2, 2.9],
                zenith: [0.12, 0.12, 0.14],
                horizon: [0.1, 0.1, 0.1],
            },
        }
    }
}

impl Light {
    /// The unit direction towards the sun.
    pub fn towards(&self) -> [f64; 3] {
        let (a, e) = (self.azimuth.to_radians(), self.elevation.to_radians());
        [e.cos() * a.cos(), e.cos() * a.sin(), e.sin()]
    }

    /// Pointed at `azimuth` and `elevation` (degrees), the elevation kept between just over
    /// level and straight up.
    #[must_use]
    pub fn aimed(self, azimuth: f64, elevation: f64) -> Self {
        Self {
            azimuth: azimuth.rem_euclid(360.0),
            elevation: elevation.clamp(2.0, 90.0),
            ..self
        }
    }

    /// Pointed along `towards` (towards the sun; any length), the rest of the light kept. The
    /// turntable points each frame's light where it was beside the camera, as a lamp in a room
    /// stays put while the job turns under it.
    #[must_use]
    pub fn pointing(self, towards: [f64; 3]) -> Self {
        let [x, y, z] = towards;
        let level = x.hypot(y);
        Self {
            azimuth: y.atan2(x).to_degrees().rem_euclid(360.0),
            elevation: z.atan2(level).to_degrees(),
            ..self
        }
    }
}

/// What is behind the job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Background {
    /// One colour, sRGB.
    Plain([u8; 3]),
    /// From the top colour down to the bottom one.
    Gradient([u8; 3], [u8; 3]),
    /// Nothing: a PNG you can lay over anything.
    Transparent,
}

impl Default for Background {
    fn default() -> Self {
        Self::Gradient([92, 96, 104], [28, 30, 34])
    }
}

impl Background {
    /// Its colour `down` of the way from the top (0) to the bottom (1); none when
    /// see-through.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a blend of two bytes"
    )]
    pub fn colour_at(self, down: f32) -> Option<[u8; 3]> {
        match self {
            Self::Plain(c) => Some(c),
            Self::Gradient(top, bottom) => {
                let t = down.clamp(0.0, 1.0);
                Some(std::array::from_fn(|k| {
                    (f32::from(top[k]) * (1.0 - t) + f32::from(bottom[k]) * t).round() as u8
                }))
            }
            Self::Transparent => None,
        }
    }
}

/// The picture's size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    /// 1920 x 1080, a screen or a video.
    #[default]
    FullHd,
    /// 3840 x 2160, a big screen or print.
    Uhd,
    /// 1080 x 1080, for listings and posts.
    Square,
    /// Any width and height.
    Custom(u32, u32),
}

/// The smallest and largest side a picture may have, pixels.
pub const SIDES: std::ops::RangeInclusive<u32> = 16..=8192;

impl Size {
    /// Its width and height, pixels, within [`SIDES`].
    pub fn pixels(self) -> (u32, u32) {
        let (w, h) = match self {
            Self::FullHd => (1920, 1080),
            Self::Uhd => (3840, 2160),
            Self::Square => (1080, 1080),
            Self::Custom(w, h) => (w, h),
        };
        (
            w.clamp(*SIDES.start(), *SIDES.end()),
            h.clamp(*SIDES.start(), *SIDES.end()),
        )
    }

    /// A smaller picture of the same shape, no wider than `width` and no taller than
    /// `height`: the window's live picture.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "pixel counts"
    )]
    pub fn fitted(self, width: u32, height: u32) -> (u32, u32) {
        let (w, h) = self.pixels();
        let scale = (f64::from(width) / f64::from(w))
            .min(f64::from(height) / f64::from(h))
            .min(1.0);
        (
            ((f64::from(w) * scale).round() as u32).max(1),
            ((f64::from(h) * scale).round() as u32).max(1),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_of_the_job_s_own_is_drawn_plain_in_that_colour() {
        let own = Stock::Custom([10, 120, 200]);
        assert_eq!(own.colour(), [10, 120, 200]);
        assert_eq!(own.grain(), None);
        assert_eq!(own.kind(), Kind::Plain);
        assert_eq!(shine(own, Finish::Oil), shine(Stock::Mdf, Finish::Oil));
    }

    #[test]
    fn every_wood_has_grain_and_a_finish_and_the_rest_do_not() {
        for stock in Stock::ALL {
            let wood = stock.grain().is_some();
            assert_eq!(stock.kind() == Kind::Wood, wood, "{stock:?}");
            if !wood {
                // a finish changes nothing on MDF, plastic or metal
                assert_eq!(shine(stock, Finish::Raw), shine(stock, Finish::Oil));
            }
        }
        // oil deepens a wood's colour and gives it a sheen raw wood has not
        let (raw, oil) = (
            shine(Stock::Oak, Finish::Raw),
            shine(Stock::Oak, Finish::Oil),
        );
        assert!(oil.deepen > raw.deepen && oil.specular > raw.specular);
    }

    #[test]
    fn the_sun_points_where_its_angles_say_and_stays_over_the_job() {
        let light = Lighting::Workshop.light().aimed(90.0, 90.0);
        let t = light.towards();
        assert!(t[2] > 0.999);
        let low = light.aimed(-90.0, -30.0);
        assert_eq!((low.azimuth, low.elevation), (270.0, 2.0));
        let t = Lighting::Workshop.light().aimed(0.0, 0.0).towards();
        assert!(t[0] > 0.99 && t[2] > 0.0, "{t:?}");
        // raking light comes in low
        assert!(Lighting::RakingLight.light().elevation < 20.0);
    }

    #[test]
    fn a_light_pointed_along_a_direction_comes_from_there() {
        let light = Lighting::Workshop.light().aimed(135.0, 50.0);
        let again = light.pointing(light.towards().map(|c| c * 3.0));
        assert!((again.azimuth - 135.0).abs() < 1e-9);
        assert!((again.elevation - 50.0).abs() < 1e-9);
        assert_eq!(again.size, light.size, "the rest of the light is its own");
        let up = light.pointing([0.0, 0.0, 2.0]);
        assert!((up.elevation - 90.0).abs() < 1e-9);
        let west = light.pointing([-1.0, 0.0, 0.0]);
        assert!((west.azimuth - 180.0).abs() < 1e-9 && west.elevation.abs() < 1e-9);
    }

    #[test]
    fn sizes_give_their_pixels_and_a_custom_one_is_kept_in_bounds() {
        assert_eq!(Size::FullHd.pixels(), (1920, 1080));
        assert_eq!(Size::Uhd.pixels(), (3840, 2160));
        assert_eq!(Size::Square.pixels(), (1080, 1080));
        assert_eq!(Size::Custom(1, 100_000).pixels(), (16, 8192));
        // the live picture keeps the shape inside the room it has
        assert_eq!(Size::FullHd.fitted(640, 640), (640, 360));
        assert_eq!(Size::Square.fitted(640, 400), (400, 400));
        assert_eq!(Size::Custom(100, 50).fitted(640, 640), (100, 50));
    }
}
