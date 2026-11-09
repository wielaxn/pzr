//! Which input moves the pan this update, and what it asks for (spec `camera.pan.priority.001`, rule P1 of `spec/render/camera.md`).
pub use crate::types::pan_surroundings::PanSurroundings;

pub use crate::types::pan_command::PanCommand;
pub use crate::types::pan_facts::PanFacts;

use crate::logic::pan_joypad::joypad_pan_target;
use crate::logic::pan_target::{aim_pan_target, pan_key_target};
use crate::logic::pan_vehicle::vehicle_pan_move;
use crate::types::vehicle_pan_move::VehiclePanMove;

/// The vehicle pan applies above this speed, forward only.
pub const VEHICLE_PAN_MIN_SPEED_KMH: f32 = 1.0;

/// P1: the first match wins, in the order vehicle, joypad, pan key, aim, return to the centre.
pub fn choose_pan(
	facts: &PanFacts,
	around: &PanSurroundings,
) -> PanCommand {
	if let Some(command) = vehicle_pan(facts, around) {
		return command;
	}
	if let Some(joypad) = &facts.joypad {
		return joypad_pan_target(joypad).map_or(PanCommand::RETURN, |target| {
			PanCommand::ApproachFraction {
				target,
			}
		});
	}
	if facts.is_first_player && facts.pan_key_held && !facts.movement_blocked {
		return PanCommand::ApproachFraction {
			target: pan_key_target(around.mouse, around.viewport),
		};
	}
	if aim_pan_applies(facts) {
		return PanCommand::ApproachFraction {
			target: aim_pan_target(around.mouse, around.viewport),
		};
	}
	PanCommand::RETURN
}

fn aim_pan_applies(facts: &PanFacts) -> bool {
	facts.is_first_player
		&& facts.pan_while_aiming
		&& !facts.game_paused
		&& facts.aiming
		&& !facts.dead
		&& !facts.mouse_over_inventory
}

fn vehicle_pan(
	facts: &PanFacts,
	around: &PanSurroundings,
) -> Option<PanCommand> {
	let vehicle = facts.vehicle.as_ref()?;
	if !facts.pan_while_driving || vehicle.speed_kmh <= VEHICLE_PAN_MIN_SPEED_KMH {
		return None;
	}
	Some(match vehicle_pan_move(vehicle, around.zoom, around.offscreen, around.player_level) {
		VehiclePanMove::ReturnSlowly {
			strength,
		} => PanCommand::ReturnToCentre {
			strength,
		},
		VehiclePanMove::Approach {
			target,
			near_picture_edge,
		} => PanCommand::ApproachAtSpeed {
			target,
			near_picture_edge,
		},
	})
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::view_geometry::player_viewport;
	use crate::types::joypad_pan_facts::JoypadPanFacts;
	use crate::types::vehicle_pan_facts::VehiclePanFacts;

	fn around() -> PanSurroundings {
		PanSurroundings {
			viewport: player_viewport(0, 1, (1280, 720)),
			mouse: (1240.0, 360.0),
			zoom: 1.0,
			offscreen: (1280, 720),
			player_level: 0.0,
		}
	}

	fn aiming() -> PanFacts {
		PanFacts {
			is_first_player: true,
			pan_while_aiming: true,
			aiming: true,
			..PanFacts::default()
		}
	}

	fn is_aim_pan(command: PanCommand) -> bool {
		matches!(command, PanCommand::ApproachFraction { target } if (target.0 - 1294.9).abs() < 1.0)
	}

	/// Oracle `a_right600`: the aim input with the mouse near the edge pans.
	#[test]
	fn aiming_pans_toward_the_mouse() {
		assert!(is_aim_pan(choose_pan(&aiming(), &around())));
	}

	/// Oracle `a_off_right600`: with the option off the pan stays at the centre.
	#[test]
	fn the_option_off_returns_to_the_centre() {
		let facts = PanFacts {
			pan_while_aiming: false,
			..aiming()
		};
		assert_eq!(choose_pan(&facts, &around()), PanCommand::RETURN);
	}

	/// Oracle `pa_aim_paused`: the aim pan is skipped while the game is paused and the pan glides back.
	#[test]
	fn a_paused_game_skips_the_aim_pan() {
		let facts = PanFacts {
			game_paused: true,
			..aiming()
		};
		assert_eq!(choose_pan(&facts, &around()), PanCommand::RETURN);
	}

	/// Oracle `pa_both`: the pan key beats the aim pan (target 1280.6, not 1294.9), and works while paused.
	#[test]
	fn the_pan_key_beats_the_aim_pan_and_works_while_paused() {
		let facts = PanFacts {
			pan_key_held: true,
			game_paused: true,
			..aiming()
		};
		let command = choose_pan(&facts, &around());
		assert!(
			matches!(command, PanCommand::ApproachFraction { target } if (target.0 - 1280.6).abs() < 1.0)
		);
	}

	#[test]
	fn a_blocked_player_cannot_use_the_pan_key() {
		let facts = PanFacts {
			is_first_player: true,
			pan_key_held: true,
			movement_blocked: true,
			..PanFacts::default()
		};
		assert_eq!(choose_pan(&facts, &around()), PanCommand::RETURN);
	}

	#[test]
	fn the_dead_and_the_player_over_the_inventory_do_not_aim_pan() {
		for facts in [
			PanFacts {
				dead: true,
				..aiming()
			},
			PanFacts {
				mouse_over_inventory: true,
				..aiming()
			},
			PanFacts {
				is_first_player: false,
				..aiming()
			},
		] {
			assert_eq!(choose_pan(&facts, &around()), PanCommand::RETURN);
		}
	}

	#[test]
	fn a_joypad_player_never_uses_the_mouse_branches() {
		let facts = PanFacts {
			pan_key_held: true,
			joypad: Some(JoypadPanFacts::default()),
			..aiming()
		};
		assert_eq!(choose_pan(&facts, &around()), PanCommand::RETURN);
	}

	#[test]
	fn the_vehicle_pan_comes_first_when_it_applies() {
		let vehicle = VehiclePanFacts {
			speed_kmh: 60.0,
			heading: (1.0, 0.0),
			smoothed_heading: (1.0, 0.0),
			..VehiclePanFacts::default()
		};
		let facts = PanFacts {
			pan_while_driving: true,
			vehicle: Some(vehicle),
			..aiming()
		};
		assert!(matches!(choose_pan(&facts, &around()), PanCommand::ApproachAtSpeed { .. }));
		let slow = PanFacts {
			vehicle: Some(VehiclePanFacts {
				speed_kmh: 1.0,
				..vehicle
			}),
			..facts
		};
		assert!(is_aim_pan(choose_pan(&slow, &around())));
		let option_off = PanFacts {
			pan_while_driving: false,
			..facts
		};
		assert!(is_aim_pan(choose_pan(&option_off, &around())));
	}
}
