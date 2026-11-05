//! The first registry (the three switches that exist in code) under each built-in profile.

#[path = "../examples/settings_probe/known_switches.rs"]
mod known_switches;

use known_switches::KNOWN_SWITCHES;
use pz_settings::{Registry, load};

fn values(profile: &str) -> [bool; 3] {
	let registry = Registry::new(&[KNOWN_SWITCHES]).unwrap();
	let settings = load(&registry, None, &[format!("profile={profile}")]).unwrap();
	[
		settings.value("quirk-spawn-last-point").unwrap(),
		settings.value("quirk-erosion-plant-picture-cycle").unwrap(),
		settings.value("fix-final-pass-filter").unwrap(),
	]
}

#[test]
fn faithful_has_both_quirks_on_and_the_fix_off() {
	assert_eq!(values("faithful"), [true, true, false]);
}

#[test]
fn faithful_cosmetic_is_faithful_until_a_cosmetic_switch_exists() {
	assert_eq!(values("faithful-cosmetic"), [true, true, false]);
}

#[test]
fn clean_has_both_quirks_off_and_the_fix_on() {
	assert_eq!(values("clean"), [false, false, true]);
}
