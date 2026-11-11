//! The aim marker of the frame: the options it reads, the install pictures it lays, where the reticle's arcs stand and whether the pointer is hidden.

use std::path::PathBuf;

use pz_options::AimMarkerOptions;
use pz_render_shared::aim_marker::{ARC_START_DISTANCE, MarkerPictures};

/// The marker's state. The program fills the options and the install when the run starts; the planning system keeps the rest.
pub struct AimMarker {
	/// The stock's options the marker reads.
	pub options: AimMarkerOptions,
	/// The install's pictures; none until the program names the install.
	pub pictures: Option<MarkerPictures>,
	/// Where the reticle's arcs stand now.
	pub arc_distance: f32,
	/// Where a script has the pointer (window pixels): the marker is drawn there and not at the mouse.
	pub scripted_pointer: Option<(f32, f32)>,
	/// The mouse's own pointer is hidden in this frame.
	pub hides_pointer: bool,
}

impl AimMarker {
	/// The marker of a run with these options and this install.
	pub fn of_run(
		options: AimMarkerOptions,
		install: PathBuf,
	) -> AimMarker {
		AimMarker {
			options,
			pictures: Some(MarkerPictures::of_install(install)),
			..AimMarker::default()
		}
	}
}

impl Default for AimMarker {
	fn default() -> AimMarker {
		AimMarker {
			options: AimMarkerOptions::default(),
			pictures: None,
			arc_distance: ARC_START_DISTANCE,
			scripted_pointer: None,
			hides_pointer: false,
		}
	}
}
