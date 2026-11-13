//! The sky of a played game: what its climate manager and its clock tell the pictures (spec lighting-sky, "Inputs").

use pz_climate::{ClimateManager, WorldClock};
use pz_entities::Runner;
use pz_render_shared::lighting::LiveClimate;

const MINUTES_PER_HOUR: f32 = 60.0;

/// The light channels of the game's climate manager and the game's hour, once the manager has updated: its channels read zero before that, and
/// the picture is then lit as a clear noon. The hour is the game minute the manager last worked on, so the picture changes when the climate does.
pub fn live_climate_of(runner: &Runner) -> Option<LiveClimate> {
	let manager = runner.resources.read::<ClimateManager>()?;
	if !manager.is_updated() {
		return None;
	}
	let clock = runner.resources.read::<WorldClock>()?;
	Some(LiveClimate {
		light_channels: manager.light_inputs(),
		hour_of_day: whole_minutes(clock.reading().hour_of_day as f32),
	})
}

/// `hour` without the seconds of its minute.
fn whole_minutes(hour: f32) -> f32 {
	(hour * MINUTES_PER_HOUR).floor() / MINUTES_PER_HOUR
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_hour_has_no_seconds() {
		assert_eq!(whole_minutes(9.0), 9.0);
		assert_eq!(whole_minutes(9.0 + 0.5 / 60.0), 9.0);
		assert!((whole_minutes(9.0 + 1.5 / 60.0) - (9.0 + 1.0 / 60.0)).abs() < 1e-6);
	}
}
