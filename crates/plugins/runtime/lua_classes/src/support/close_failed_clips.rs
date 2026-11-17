//! The switch that closes the clips a failed `prerender` or `render` left open (registry row Q345; spec/ui/drawing.md D30).
//!
//! The original leaves such a clip on for the rest of the frame and the frames after it, so one broken window blanks every interface element drawn
//! after it. A cosmetic fix: on in the player default profile (`faithful-cosmetic`) and in `clean`, off in `faithful`.

use pz_settings::{SwitchDecl, SwitchKind, SwitchScope};

/// Q345: the clips a failed `prerender` or `render` opened are closed when the call ends; the error is still raised and logged.
pub const CLOSE_FAILED_CLIPS: &str = "fix-close-failed-clips";

/// The switch, as the Lua classes declare it to the registry.
pub const CLOSE_FAILED_CLIPS_SWITCHES: &[SwitchDecl] = &[SwitchDecl {
	registry_id: "Q345",
	slug: CLOSE_FAILED_CLIPS,
	namespace: "faithful.render.cosmetic.close-failed-clips",
	kind: SwitchKind::Cosmetic,
	description: "When the Lua of a window raises an error in its drawing after it turned a clip on, the original leaves the clip on, and everything drawn after it in that frame and the frames after is cut away, so one broken window hides the whole interface (menus included). On, the clips that drawing call opened and did not close are closed when it ends, so only the broken window draws wrongly; the error is still raised and logged. A window whose drawing does not fail is untouched.",
	scope: SwitchScope::ClientLocal,
	restart_required: false,
}];

#[cfg(test)]
mod tests {
	use pz_settings::{Registry, load};

	use super::*;

	fn closes_failed_clips_in(profile: &str) -> bool {
		let registry = Registry::new(&[CLOSE_FAILED_CLIPS_SWITCHES])
			.expect("the declarations are well formed");
		let pairs = [format!("profile={profile}")];
		load(&registry, None, &pairs)
			.expect("settings")
			.value(CLOSE_FAILED_CLIPS)
			.expect("a declared switch has a value")
	}

	#[test]
	fn the_clips_are_closed_in_the_player_default_and_clean_and_not_in_faithful() {
		assert!(!closes_failed_clips_in("faithful"));
		assert!(closes_failed_clips_in("faithful-cosmetic"));
		assert!(closes_failed_clips_in("clean"));
	}
}
