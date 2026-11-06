//! The first registry (the switches of crates that do not declare their own yet) under each built-in profile.

#[path = "../examples/settings_probe/known_switches.rs"]
mod known_switches;

use known_switches::KNOWN_SWITCHES;
use pz_settings::{Registry, load};

fn values(profile: &str) -> [bool; 2] {
	let registry = Registry::new(&[KNOWN_SWITCHES]).unwrap();
	let settings = load(&registry, None, &[format!("profile={profile}")]).unwrap();
	[
		settings.value("quirk-spawn-last-point").unwrap(),
		settings.value("quirk-erosion-plant-picture-cycle").unwrap(),
	]
}

#[test]
fn faithful_has_both_quirks_on() {
	assert_eq!(values("faithful"), [true, true]);
}

#[test]
fn faithful_cosmetic_is_faithful_until_a_cosmetic_switch_exists() {
	assert_eq!(values("faithful-cosmetic"), [true, true]);
}

#[test]
fn clean_has_both_quirks_off() {
	assert_eq!(values("clean"), [false, false]);
}
