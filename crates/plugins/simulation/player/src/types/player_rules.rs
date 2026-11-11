//! The player's rules the settings decided.

use std::collections::BTreeMap;

use pz_settings::ResolvedSettings;

use crate::logic::rules::{SMOOTH_STOP, TOGGLE_TO_SNEAK, WALL_CLEARANCE, WALL_CLEARANCE_TILES};
use crate::types::PlayerControls;

/// The clearance the setting starts with, in squares: the stock's head-on stop is 0.43 to 0.5 from a wall and the drift after the keys
/// are released settles at 0.32, so a slide along a wall is kept as far as the settle.
pub const DEFAULT_WALL_CLEARANCE: f64 = 0.3;
/// The clearance can be set between nothing and half a square (a corridor of one square is walkable with it).
pub const WALL_CLEARANCE_RANGE: (f64, f64) = (0.0, 0.5);

/// The player's rules the settings decided.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerRules {
	/// Q302: how far from the line of a wall the player is kept while it moves, in squares; nothing reproduces the original.
	pub wall_clearance: f64,
	/// Q310: a player that releases every key while its body still turns glides to a stop with no turn-in-place clip; off reproduces the
	/// original's stop-dead-and-slide.
	pub smooth_stop: bool,
	/// Q306: how the sneak key acts (the run and sprint keys follow the stock's client options, not the rules).
	pub controls: PlayerControls,
}

impl PlayerRules {
	/// The stock's behaviour: the player may come right up to a wall it slides along.
	pub const FAITHFUL: PlayerRules = PlayerRules {
		wall_clearance: 0.0,
		smooth_stop: false,
		controls: PlayerControls::STOCK,
	};

	/// The rules the settings decided, with the numbers of the settings file and the command line. A switch the settings do not know
	/// keeps the stock behaviour.
	pub fn from_settings(
		settings: &ResolvedSettings,
		numbers: &BTreeMap<String, f64>,
	) -> PlayerRules {
		// pzr:ext Q302 faithful.sim.cosmetic.wall-clearance the player is kept a set distance from the line of a wall while it moves; on in the player default and the clean profile, off in the faithful one
		let clearance_on = settings.value(WALL_CLEARANCE).unwrap_or(false);
		let wanted = numbers.get(WALL_CLEARANCE_TILES).copied().unwrap_or(DEFAULT_WALL_CLEARANCE);
		PlayerRules {
			wall_clearance: if clearance_on {
				wanted.clamp(WALL_CLEARANCE_RANGE.0, WALL_CLEARANCE_RANGE.1)
			} else {
				0.0
			},
			// pzr:ext Q310 faithful.sim.cosmetic.smooth-stop a player that lets go of every key while its body still turns glides to a stop with no turn-in-place clip; on in the player default and the clean profile, off in the faithful one
			smooth_stop: settings.value(SMOOTH_STOP).unwrap_or(false),
			controls: controls_of(settings),
		}
	}
}

/// The sneak key's control as the settings decided it; a switch the settings do not know keeps the stock's value.
fn controls_of(settings: &ResolvedSettings) -> PlayerControls {
	// pzr:ext D110 faithful.controls.toggle-to-sneak the sneak key can be a hold, where the stock has only a toggle; the stock's toggle is the default
	PlayerControls {
		sneak_toggles: settings
			.value(TOGGLE_TO_SNEAK)
			.unwrap_or(PlayerControls::STOCK.sneak_toggles),
	}
}
