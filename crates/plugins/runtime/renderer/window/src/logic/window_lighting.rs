//! Whether a window lights the world: always, unless the harness asks to follow the scene file's switch.

use pz_render_shared::rules::RenderRules;
use pz_render_shared::view::Lighting;

/// The lighting of a window's pictures. A scene file's debug option that switches the lighting off belongs to the stock's pictures of the controlled
/// scenes; the window a player looks into lights the world (the squares he has not seen are dark, `spec/render/vision-darkening.md`) in every profile.
/// With the rule `scene_lighting_option_is_honoured` the window follows the scene (`scene_says`), which the window harness needs to equal the
/// offscreen pictures it is compared with.
pub fn lighting_of_a_window(
	rules: &RenderRules,
	scene_says: Lighting,
) -> Lighting {
	if rules.scene_lighting_option_is_honoured {
		scene_says
	} else {
		Lighting::FieldOfView
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_player_window_is_lit_whatever_the_scene_says_in_every_profile() {
		for profile in ["faithful", "faithful-cosmetic", "clean"] {
			let rules = RenderRules::for_profile::<&str>(profile, &[]).unwrap();
			assert_eq!(
				lighting_of_a_window(&rules, Lighting::Off),
				Lighting::FieldOfView,
				"{profile}"
			);
		}
	}

	#[test]
	fn the_harness_can_ask_the_window_to_follow_the_scene() {
		let rules =
			RenderRules::for_profile("faithful", &["extra-honour-scene-lighting-option=true"])
				.unwrap();
		assert_eq!(lighting_of_a_window(&rules, Lighting::Off), Lighting::Off);
		assert_eq!(lighting_of_a_window(&rules, Lighting::FieldOfView), Lighting::FieldOfView);
	}
}
