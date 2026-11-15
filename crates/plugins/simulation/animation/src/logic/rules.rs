//! The animation's own settings: which variant of the idle blend a game plays (registry row D312) and whether the arms of a held aim stay in
//! the aim pose through a tap of a movement key (registry row Q339); `docs/design/engine-settings.md`.

use std::collections::BTreeMap;

use pz_settings::{NumberDecl, SwitchDecl, SwitchKind, SwitchScope};

use crate::ecs::resources::idle_blend_variant::IdleBlendVariant;

/// The number that pins the idle blend's variant: 0 draws it per node file (the stock's way, and the default in every profile), 1 pins
/// variant X (the breathing clip has its small share), 2 pins variant Y (no breathing).
pub const IDLE_BLEND_VARIANT: &str = "extra-idle-blend-variant";

/// Q339: the drawn arms of a held aim stay in the aim pose while a movement key is tapped. A cosmetic fix: on in the player default
/// profile (`faithful-cosmetic`) and in `clean`, off in `faithful`.
pub const AIM_ARMS_THROUGH_TAPS: &str = "fix-aim-arms-through-taps";

/// Every animation switch, as the animation plugin declares them to the registry.
pub const ANIMATION_SWITCHES: &[SwitchDecl] = &[SwitchDecl {
	registry_id: "Q339",
	slug: AIM_ARMS_THROUGH_TAPS,
	namespace: "faithful.render.cosmetic.aim-arms-through-taps",
	kind: SwitchKind::Cosmetic,
	description: "With the aim held, tapping a movement key every few updates hands the animation's nodes over each time and the arms are drawn from the pose of the update before, so they rise and the hand crosses in front of the body; the original draws that. On, the drawn arms and spine keep the aim pose through the taps. Only the drawn pose changes: the movement, the clip weights and the body angle stay the original's.",
	scope: SwitchScope::ClientLocal,
	restart_required: false,
}];

/// The value that draws the variant.
const DRAWN: f64 = 0.0;
/// The value that pins variant X.
const PINNED_X: f64 = 1.0;
/// The value that pins variant Y.
const PINNED_Y: f64 = 2.0;

/// Every animation number, as the animation plugin declares them to the registry.
pub const ANIMATION_NUMBERS: &[NumberDecl] = &[NumberDecl {
	name: IDLE_BLEND_VARIANT,
	default: DRAWN,
	range: (DRAWN, PINNED_Y),
	description: "The idle blend's variant: 0 draws it per game (the original draws it at each start), 1 plays the variant with the breathing share of 0.011, 2 the variant with none. A harness that compares with a stock capture pins the capture's variant.",
}];

/// The idle blend's variant the numbers of the settings decided; a number the settings do not carry draws the variant.
pub fn idle_blend_variant_from(numbers: &BTreeMap<String, f64>) -> IdleBlendVariant {
	// pzr:ext D312 the idle blend's variant can be pinned by a setting, where the original draws it at each game start; drawn by default in every profile
	let wanted =
		numbers.get(IDLE_BLEND_VARIANT).copied().unwrap_or(DRAWN).clamp(DRAWN, PINNED_Y).round();
	if wanted == PINNED_X {
		IdleBlendVariant::X
	} else if wanted == PINNED_Y {
		IdleBlendVariant::Y
	} else {
		IdleBlendVariant::Random
	}
}

#[cfg(test)]
mod tests {
	use pz_settings::{Registry, load, load_declared_numbers};

	use super::*;

	fn variant_of(pairs: &[&str]) -> IdleBlendVariant {
		let registry =
			Registry::new(&[]).expect("an empty registry").with_numbers(&[ANIMATION_NUMBERS]);
		let numbers = load_declared_numbers(&registry, None, pairs).expect("numbers");
		idle_blend_variant_from(&numbers)
	}

	#[test]
	fn the_variant_is_drawn_unless_the_setting_pins_it() {
		assert_eq!(variant_of(&[]), IdleBlendVariant::Random);
		assert_eq!(variant_of(&["number.extra-idle-blend-variant=0"]), IdleBlendVariant::Random);
		assert_eq!(variant_of(&["number.extra-idle-blend-variant=1"]), IdleBlendVariant::X);
		assert_eq!(variant_of(&["number.extra-idle-blend-variant=2"]), IdleBlendVariant::Y);
		assert_eq!(variant_of(&["number.extra-idle-blend-variant=7"]), IdleBlendVariant::Y);
	}

	fn aim_arms_through_taps_in(profile: &str) -> bool {
		let registry =
			Registry::new(&[ANIMATION_SWITCHES]).expect("the declarations are well formed");
		let pairs = [format!("profile={profile}")];
		load(&registry, None, &pairs)
			.expect("settings")
			.value(AIM_ARMS_THROUGH_TAPS)
			.expect("a declared switch has a value")
	}

	#[test]
	fn the_arms_stay_in_the_aim_pose_in_the_player_default_and_clean_and_not_in_faithful() {
		assert!(!aim_arms_through_taps_in("faithful"));
		assert!(aim_arms_through_taps_in("faithful-cosmetic"));
		assert!(aim_arms_through_taps_in("clean"));
	}
}
