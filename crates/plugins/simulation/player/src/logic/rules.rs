//! The player's switches (`docs/design/engine-settings.md`, registry rows in `docs/parity/fixes.md`).
//!
//! A switch of kind `Cosmetic` is on in the player default profile (`faithful-cosmetic`) and in `clean`, off in `faithful`.

use pz_settings::{NumberDecl, SwitchDecl, SwitchKind, SwitchScope};

pub use crate::types::player_rules::{DEFAULT_WALL_CLEARANCE, PlayerRules, WALL_CLEARANCE_RANGE};

/// Q302: the player is kept a set distance from the line of a wall while it moves.
pub const WALL_CLEARANCE: &str = "extra-wall-clearance";
/// The number that sets that distance, in squares (starting value 0.3, between 0 and 0.5).
pub const WALL_CLEARANCE_TILES: &str = "extra-wall-clearance-tiles";

/// Q310: a player that lets go of every key while its body still turns glides to a stop without the turn-in-place clip.
pub const SMOOTH_STOP: &str = "extra-smooth-stop";

/// Q306 (D110): a press of the sneak key flips sneaking (the stock's way, on); off, the player sneaks while the key is held. The stock has
/// no option for it, so it is the engine's own switch. The run, sprint and double-tap toggles are the stock's client options
/// (`toggleToRun`, `toggleToSprint`, `dblTapJogToSprint`), read from `pz-options`, not switches.
pub const TOGGLE_TO_SNEAK: &str = "toggle-to-sneak";

/// The sneak switch is the same in every profile, because it is a choice of the player and not a fix. Its starting value is the stock's
/// way.
const fn control_switch(
	registry_id: &'static str,
	slug: &'static str,
	namespace: &'static str,
	on_by_default: bool,
	description: &'static str,
) -> SwitchDecl {
	SwitchDecl {
		registry_id,
		slug,
		namespace,
		kind: SwitchKind::Option(on_by_default),
		description,
		scope: SwitchScope::ClientLocal,
		restart_required: false,
	}
}

/// Every player switch, as the player plugin declares them to the registry.
pub const PLAYER_SWITCHES: &[SwitchDecl] = &[
	control_switch(
		"Q306",
		TOGGLE_TO_SNEAK,
		"faithful.controls.toggle-to-sneak",
		true,
		"One press of the sneak key flips sneaking (the stock's way). Off: the player sneaks only while the key is held.",
	),
	WALL_CLEARANCE_SWITCH,
	SMOOTH_STOP_SWITCH,
];

/// Every player number, as the player plugin declares them to the registry.
pub const PLAYER_NUMBERS: &[NumberDecl] = &[NumberDecl {
	name: WALL_CLEARANCE_TILES,
	default: DEFAULT_WALL_CLEARANCE,
	range: WALL_CLEARANCE_RANGE,
	description: "How far from the line of a wall the player is kept, in squares (used when extra-wall-clearance is on).",
}];

const WALL_CLEARANCE_SWITCH: SwitchDecl = SwitchDecl {
	registry_id: "Q302",
	slug: WALL_CLEARANCE,
	namespace: "faithful.sim.cosmetic.wall-clearance",
	kind: SwitchKind::Cosmetic,
	description: "The player is kept at least the distance set by the number extra-wall-clearance-tiles (starting value 0.3 of a square) from the line of a wall, a window or a shut door while it moves, so that its feet do not sit against the wall it slides along; the original lets it come right up to it. A doorway or gap is never narrowed, and a corridor narrower than twice the distance keeps half its width.",
	scope: SwitchScope::ClientLocal,
	restart_required: false,
};

const SMOOTH_STOP_SWITCH: SwitchDecl = SwitchDecl {
	registry_id: "Q310",
	slug: SMOOTH_STOP,
	namespace: "faithful.sim.cosmetic.smooth-stop",
	kind: SwitchKind::Cosmetic,
	description: "A player that lets go of every key while it still runs or sprints and its body still turns towards the last key keeps gliding to a stop, the body turning as it goes; the original plays the turn-in-place clip at once, which stops the player dead for about ten updates and lets it slide on again.",
	scope: SwitchScope::ClientLocal,
	restart_required: false,
};

#[cfg(test)]
mod tests {
	use std::collections::BTreeMap;

	use pz_settings::{Registry, load, load_numbers};

	use super::*;
	use crate::types::PlayerControls;

	fn rules_of(
		profile: &str,
		overrides: &[&str],
	) -> PlayerRules {
		let registry = Registry::new(&[PLAYER_SWITCHES]).expect("the declarations are well formed");
		let mut pairs = vec![format!("profile={profile}")];
		pairs.extend(overrides.iter().map(|pair| (*pair).to_owned()));
		let numbers = load_numbers(None, &pairs).expect("numbers");
		PlayerRules::from_settings(&load(&registry, None, &pairs).expect("settings"), &numbers)
	}

	#[test]
	fn the_clearance_is_off_in_the_faithful_profile_and_on_in_the_player_default_and_clean() {
		assert_eq!(rules_of("faithful", &[]), PlayerRules::FAITHFUL);
		assert_eq!(rules_of("faithful-cosmetic", &[]).wall_clearance, 0.3);
		assert_eq!(rules_of("clean", &[]).wall_clearance, 0.3);
	}

	#[test]
	fn the_number_sets_the_distance_within_its_range_and_the_switch_turns_it_off() {
		assert_eq!(
			rules_of("clean", &["number.extra-wall-clearance-tiles=0.2"]).wall_clearance,
			0.2
		);
		assert_eq!(rules_of("clean", &["number.extra-wall-clearance-tiles=2"]).wall_clearance, 0.5);
		assert_eq!(
			rules_of("clean", &["extra-wall-clearance=false", "extra-smooth-stop=false"]),
			PlayerRules::FAITHFUL
		);
		assert_eq!(
			rules_of("faithful", &["extra-wall-clearance=true"]).wall_clearance,
			0.3,
			"{:?}",
			BTreeMap::<String, f64>::new()
		);
	}

	#[test]
	fn the_smooth_stop_is_off_in_the_faithful_profile_and_on_in_the_player_default_and_clean() {
		assert!(!rules_of("faithful", &[]).smooth_stop);
		assert!(rules_of("faithful-cosmetic", &[]).smooth_stop);
		assert!(rules_of("clean", &[]).smooth_stop);
		assert!(!rules_of("faithful-cosmetic", &["extra-smooth-stop=false"]).smooth_stop);
		assert!(rules_of("faithful", &["extra-smooth-stop=true"]).smooth_stop);
	}

	#[test]
	fn the_sneak_toggle_is_the_stocks_in_every_profile_and_can_be_set() {
		for profile in ["faithful", "faithful-cosmetic", "clean"] {
			assert_eq!(rules_of(profile, &[]).controls, PlayerControls::STOCK, "{profile}");
		}
		assert!(!rules_of("faithful", &["toggle-to-sneak=false"]).controls.sneak_toggles);
	}
}
