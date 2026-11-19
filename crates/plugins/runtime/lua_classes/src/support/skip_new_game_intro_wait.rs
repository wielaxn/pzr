//! The switch that lets the click prompt of a new game's loading screen show as soon as the world is ready (registry row Q348, deviation D1556).
//!
//! The stock holds the prompt back until the three intro texts have run their 33 seconds, so a player who only wants the game waits half a minute
//! after the world is built. An extension: on in the player default profile (`faithful-cosmetic`) and in `clean`, off in `faithful`. The intro
//! texts still play and fade as they do; only the wait for them goes.

use pz_settings::{SwitchDecl, SwitchKind, SwitchScope};

/// Q348: the prompt of a new game's loading screen shows when the world is ready, without waiting for the intro texts to end.
pub const SKIP_NEW_GAME_INTRO_WAIT: &str = "skip-new-game-intro-wait";

/// The switch, as the Lua classes declare it to the registry. Its kind is the one whose value follows the profiles the way this extension
/// should (off in `faithful`, on in `faithful-cosmetic` and `clean`).
pub const SKIP_NEW_GAME_INTRO_WAIT_SWITCHES: &[SwitchDecl] = &[SwitchDecl {
	registry_id: "Q348",
	slug: SKIP_NEW_GAME_INTRO_WAIT,
	namespace: "faithful.render.cosmetic.new-game-intro-wait",
	kind: SwitchKind::Cosmetic,
	description: "A new game's loading screen shows three intro texts for 33 seconds and the original holds the click prompt back until they are over, even when the world was built long before. On, the prompt shows as soon as the world is ready and a click enters the game; the texts still play and fade as they do. A game that is loaded is untouched (its prompt never waited).",
	scope: SwitchScope::ClientLocal,
	restart_required: false,
}];

#[cfg(test)]
mod tests {
	use pz_settings::{Registry, load};

	use super::*;

	fn skips_the_wait_in(profile: &str) -> bool {
		let registry = Registry::new(&[SKIP_NEW_GAME_INTRO_WAIT_SWITCHES])
			.expect("the declarations are well formed");
		let pairs = [format!("profile={profile}")];
		load(&registry, None, &pairs)
			.expect("settings")
			.value(SKIP_NEW_GAME_INTRO_WAIT)
			.expect("a declared switch has a value")
	}

	#[test]
	fn the_wait_is_skipped_in_the_player_default_and_clean_and_kept_in_faithful() {
		assert!(!skips_the_wait_in("faithful"));
		assert!(skips_the_wait_in("faithful-cosmetic"));
		assert!(skips_the_wait_in("clean"));
	}

	#[test]
	fn a_pair_on_the_command_line_decides_either_way() {
		let registry = Registry::new(&[SKIP_NEW_GAME_INTRO_WAIT_SWITCHES]).expect("well formed");
		let value = |pairs: &[&str]| {
			let pairs: Vec<String> = pairs.iter().map(|p| (*p).to_owned()).collect();
			load(&registry, None, &pairs).expect("settings").value(SKIP_NEW_GAME_INTRO_WAIT)
		};
		assert_eq!(value(&["profile=faithful", "skip-new-game-intro-wait=true"]), Some(true));
		assert_eq!(value(&["profile=clean", "skip-new-game-intro-wait=false"]), Some(false));
	}
}
