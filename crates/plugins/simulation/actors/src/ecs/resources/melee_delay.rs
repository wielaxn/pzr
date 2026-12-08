//! The wait between two melee swings of the local player (spec weapon-melee WM5, player-combat PA26).

/// How much the delay falls in an update of multiplier 1: the stock counts 12 as 19.2 updates at multiplier 1, so the fall is 0.625 an update.
pub const FALL_PER_MULTIPLIER: f32 = 0.625;

/// The delay the swing's animation set at its end (12 after a swing, 8 after a knife stab or a shove, 5 after a stomp, 0 after a knife's critical
/// stab). A melee press is refused while it is above 0.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct MeleeDelay(pub f32);

impl MeleeDelay {
	/// One update of `multiplier` has passed: the delay falls, and does not go below 0.
	pub fn fall(
		&mut self,
		multiplier: f32,
	) {
		self.0 = (self.0 - FALL_PER_MULTIPLIER * multiplier).max(0.0);
	}

	/// Whether a melee press is refused for the delay.
	pub fn blocks_a_press(self) -> bool {
		self.0 > 0.0
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_delay_of_a_swing_runs_out_in_nineteen_point_two_updates_and_never_goes_negative() {
		let mut delay = MeleeDelay(12.0);
		let mut updates = 0;
		while delay.blocks_a_press() {
			delay.fall(1.0);
			updates += 1;
		}
		assert_eq!(updates, 20);
		delay.fall(1.0);
		assert_eq!(delay.0, 0.0);
	}

	#[test]
	fn at_the_live_multiplier_the_delay_falls_half_a_unit_an_update() {
		let mut delay = MeleeDelay(12.0);
		delay.fall(0.8);
		assert!((delay.0 - 11.5).abs() < 1e-6);
	}
}
