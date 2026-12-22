//! The GPU errors the window survives: a surface the card was too busy to set up again
//! closes nothing (#1043); every other error still stops the app, as wgpu does by default.

use eframe::egui_wgpu::{self, wgpu};

/// Whether a GPU error is one the window gets over by itself, so must not close the app:
/// the window's surface that could not be set up again this frame (the card busy with
/// another program, #1043), or whose next picture could not be had because of it. The next
/// frame sets the surface up again ([`surface_status`]).
pub fn survivable(error: &wgpu::Error) -> bool {
    match error {
        wgpu::Error::Validation { description, .. } | wgpu::Error::Internal { description, .. } => {
            description.contains("Surface::configure")
                || description.contains("Surface::get_current_texture")
        }
        wgpu::Error::OutOfMemory { .. } => false,
    }
}

/// What the window does when it can't have the next picture to draw in: eframe's own
/// answers, but a surface error caught by [`on_error`] sets the surface up again, rather
/// than skipping frames for ever with a blank window.
pub fn surface_status(status: &wgpu::CurrentSurfaceTexture) -> egui_wgpu::SurfaceErrorAction {
    use egui_wgpu::SurfaceErrorAction as Do;
    use wgpu::CurrentSurfaceTexture as Got;
    match status {
        Got::Outdated | Got::Validation => {
            log::debug!("Setting the window's surface up again after: {status:?}");
            Do::Reconfigure
        }
        Got::Lost => Do::RecreateSurface,
        _ => Do::SkipFrame,
    }
}

/// What the window's device does with a GPU error nothing else caught: a [`survivable`]
/// one is logged and the app goes on; any other stops it, as wgpu does by default, since
/// drawing on after it could show something wrong.
#[expect(
    clippy::needless_pass_by_value,
    reason = "wgpu hands its error handler the error by value"
)]
pub fn on_error(error: wgpu::Error) {
    if survivable(&error) {
        log::warn!("GPU hiccup, carrying on: {error}");
    } else {
        log::error!("GPU error: {error}");
        panic!("wgpu error: {error}\n");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_surface_that_cannot_be_set_up_this_frame_does_not_close_the_app() {
        let error = |description: &str| wgpu::Error::Validation {
            source: Box::new(std::io::Error::other("busy")),
            description: description.to_owned(),
        };
        let busy = error(
            "Validation Error\n\nCaused by:\n  In Surface::configure\n    Failed to wait for GPU \
             to come idle before reconfiguring the Surface\n",
        );
        assert!(survivable(&busy));
        // no panic: logged and carried on
        on_error(busy);
        // anything else still stops the app
        assert!(!survivable(&error(
            "In Queue::submit\n  Buffer is destroyed"
        )));
        let caught = std::panic::catch_unwind(|| on_error(error("In Queue::submit")));
        assert!(caught.is_err());
        // the picture that then can't be had is survived too, and the surface set up again
        assert!(survivable(&error(
            "In Surface::get_current_texture_view\n  Surface is not configured for presentation"
        )));
        assert!(matches!(
            surface_status(&wgpu::CurrentSurfaceTexture::Validation),
            egui_wgpu::SurfaceErrorAction::Reconfigure
        ));
        assert!(matches!(
            surface_status(&wgpu::CurrentSurfaceTexture::Lost),
            egui_wgpu::SurfaceErrorAction::RecreateSurface
        ));
        assert!(matches!(
            surface_status(&wgpu::CurrentSurfaceTexture::Occluded),
            egui_wgpu::SurfaceErrorAction::SkipFrame
        ));
    }
}
