//! The backend's step: it moves time forward and reports the sounds that ended.

use pz_entities::{Res, ResMut, Time};

use crate::ecs::resources::audio_device::AudioDevice;

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// Steps the backend once per tick, with the time the tick covers.
pub fn step_backend(
	time: Res<Time>,
	mut device: ResMut<AudioDevice>,
) {
	// pzr:dev D039 the backend step gets the span the tick covers, where the earlier client passed the real time since the last frame
	device.update(milliseconds_of(time.delta()));
}

/// A span of seconds as whole milliseconds, rounded; a span too long for the type counts as its largest.
fn milliseconds_of(seconds: f64) -> u32 {
	(seconds * MILLISECONDS_PER_SECOND).round().clamp(0.0, f64::from(u32::MAX)) as u32
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_sixtieth_of_a_second_is_seventeen_milliseconds_and_nonsense_is_clamped() {
		assert_eq!(milliseconds_of(1.0 / 60.0), 17);
		assert_eq!(milliseconds_of(-1.0), 0);
		assert_eq!(milliseconds_of(1e30), u32::MAX);
	}
}
