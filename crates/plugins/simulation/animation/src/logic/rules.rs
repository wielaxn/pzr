//! The animation's own setting: which variant of the idle blend a game plays (`docs/design/engine-settings.md`, registry row D312).

use std::collections::BTreeMap;

use pz_settings::NumberDecl;

use crate::ecs::resources::idle_blend_variant::IdleBlendVariant;

/// The number that pins the idle blend's variant: 0 draws it per node file (the stock's way, and the default in every profile), 1 pins
/// variant X (the breathing clip has its small share), 2 pins variant Y (no breathing).
pub const IDLE_BLEND_VARIANT: &str = "extra-idle-blend-variant";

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
	use pz_settings::{Registry, load_declared_numbers};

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
}
