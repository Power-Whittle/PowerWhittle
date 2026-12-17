//! Final Rendering: a still picture of the job as carved (or as designed), lit like a photo.
//!
//! This crate holds what can be worked out without a window: the height grid and its
//! max-height pyramid ([`grid`]), the ray-march through it on the processor ([`march`], the
//! twin of the shader's), the path tracer's shader itself ([`SHADER`]) and what it is told
//! ([`scene`]), the looks a picture can have ([`look`]), the warm-up that holds a picture
//! back until its grain is under the quality's target ([`warm_up`]), the edge-keeping
//! clean-up after it ([`clean_up`]), putting the tiles together ([`tiles`]) and the PNG
//! ([`picture`]), and the choice of what to draw ([`source`]). The app runs the shader on
//! its window's card and shows the window.

// ray maths reads best in its own letters: o + t d, the depth z, the cell i at x and y
#![allow(clippy::many_single_char_names)]

pub mod clean_up;
pub mod gif;
pub mod grid;
pub mod look;
pub mod march;
pub mod picture;
pub mod scene;
pub mod source;
pub mod tiles;
pub mod turntable;
pub mod warm_up;

/// The path tracer, WGSL: `trace` adds samples to a tile, `measure` sums its grain.
pub const SHADER: &str = include_str!("trace.wgsl");

#[cfg(test)]
mod tests {
    use super::SHADER;

    fn module() -> naga::Module {
        let module = naga::front::wgsl::parse_str(SHADER).unwrap_or_else(|e| panic!("{e}"));
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .unwrap_or_else(|e| panic!("{e:?}"));
        module
    }

    #[test]
    fn the_shader_is_valid_wgsl_with_its_two_entry_points() {
        let m = module();
        let mut names: Vec<&str> = m.entry_points.iter().map(|e| e.name.as_str()).collect();
        names.sort_unstable();
        assert_eq!(names, ["measure", "trace"]);
    }

    /// Windows' shader compiler refuses a function whose value comes back only from inside
    /// an if or a switch, even when every branch returns: every function that gives a value
    /// ends in a plain return.
    #[test]
    fn every_shader_function_ends_in_a_return_so_directx_builds_it() {
        let m = module();
        let unended: Vec<&str> = m
            .functions
            .iter()
            .map(|(_, f)| f)
            .filter(|f| f.result.is_some())
            .filter(|f| !matches!(f.body.last(), Some(naga::Statement::Return { .. })))
            .map(|f| f.name.as_deref().unwrap_or("?"))
            .collect();
        assert!(
            unended.is_empty(),
            "these end without a plain return: {unended:?}"
        );
    }

    /// The shader's `Scene` is as many bytes as [`super::scene::Scene::uniform`] packs.
    #[test]
    fn the_shader_s_scene_is_the_size_packed() {
        let m = module();
        let scene = m
            .types
            .iter()
            .find(|(_, t)| t.name.as_deref() == Some("Scene"))
            .expect("a Scene");
        let mut layouter = naga::proc::Layouter::default();
        layouter.update(m.to_ctx()).expect("laid out");
        assert_eq!(layouter[scene.0].size as usize, super::scene::SCENE_BYTES);
    }
}
