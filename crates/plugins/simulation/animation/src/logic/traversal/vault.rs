//! How a fence vault that the player starts is told to the action machine (player-traversal TV6, TV31).

use pz_player::VaultOutcome;

use super::variables::{FALL, OBSTACLE, SUCCESS};

/// The event that starts the vault state: it is reported in the update the run is stopped by the fence.
pub const CLIMB_FENCE_EVENT: &str = "EventClimbFence";

/// The text of the outcome variable for a vault's outcome.
pub fn outcome_text(outcome: VaultOutcome) -> &'static str {
	match outcome {
		VaultOutcome::Success => SUCCESS,
		VaultOutcome::Obstacle => OBSTACLE,
		VaultOutcome::Fall => FALL,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_outcomes_read_as_the_nodes_name_them() {
		assert_eq!(outcome_text(VaultOutcome::Success), "success");
		assert_eq!(outcome_text(VaultOutcome::Obstacle), "obstacle");
		assert_eq!(outcome_text(VaultOutcome::Fall), "fall");
	}
}
