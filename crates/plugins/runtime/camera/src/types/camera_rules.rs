//! The camera's rules the settings decided.

use pz_settings::ResolvedSettings;

use crate::logic::pan_motion::PanClockKind;
use crate::logic::rules::{PAN_CLOCK, WIDE_WINDOW_ZOOM};

/// The camera's rules the settings decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CameraRules {
	/// Q280: the pan's clock counts whole milliseconds.
	pub pan_clock_in_whole_milliseconds: bool,
	/// Q281: the reported zoom is scaled down for a window wider than at load.
	pub zoom_scaled_for_wide_windows: bool,
}

impl CameraRules {
	/// The stock camera's behaviour.
	pub const FAITHFUL: CameraRules = CameraRules {
		pan_clock_in_whole_milliseconds: true,
		zoom_scaled_for_wide_windows: true,
	};

	/// Every quirk off.
	pub const CLEAN: CameraRules = CameraRules {
		pan_clock_in_whole_milliseconds: false,
		zoom_scaled_for_wide_windows: false,
	};

	/// The rules the settings decided. A switch the settings do not know keeps the stock behaviour.
	pub fn from_settings(settings: &ResolvedSettings) -> CameraRules {
		let stock = CameraRules::FAITHFUL;
		let on = |slug: &str, fallback: bool| settings.value(slug).unwrap_or(fallback);
		CameraRules {
			// pzr:quirk Q280 faithful.camera.pan-clock the pan rates count the wall clock in whole milliseconds; the clean profile uses the frame's exact time
			pan_clock_in_whole_milliseconds: on(PAN_CLOCK, stock.pan_clock_in_whole_milliseconds),
			// pzr:quirk Q281 faithful.camera.zoom-load-size a window wider than at load reports a smaller zoom and shows the same area; the clean profile shows more
			zoom_scaled_for_wide_windows: on(WIDE_WINDOW_ZOOM, stock.zoom_scaled_for_wide_windows),
		}
	}

	/// How the pan's clock counts.
	pub fn pan_clock(&self) -> PanClockKind {
		if self.pan_clock_in_whole_milliseconds {
			PanClockKind::WholeMilliseconds
		} else {
			PanClockKind::ExactFrameTime
		}
	}
}
