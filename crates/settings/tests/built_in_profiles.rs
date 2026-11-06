//! The three built-in profiles on the invented registry.

mod common;

use common::*;
use pz_settings::{ResolvedSettings, load};

fn under(profile: &str) -> ResolvedSettings {
	load(&sample_registry(), None, &[format!("profile={profile}")]).unwrap()
}

#[test]
fn faithful_forces_every_switch_to_the_original() {
	let settings = under("faithful");
	for switch in settings.switches() {
		assert_eq!(
			switch.value,
			switch.decl.kind.faithful_value(),
			"{}",
			switch.decl.slug
		);
	}
	assert_eq!(settings.value("quirk-alpha-swing"), Some(true));
	assert_eq!(settings.value("fix-stray-pixels"), Some(false));
}

#[test]
fn clean_has_quirks_off_and_fixes_on() {
	let settings = under("clean");
	for switch in settings.switches() {
		assert_eq!(
			switch.value,
			switch.decl.kind.clean_value(),
			"{}",
			switch.decl.slug
		);
	}
	assert_eq!(settings.value("quirk-alpha-swing"), Some(false));
	assert_eq!(settings.value("fix-delta-glare"), Some(true));
}

#[test]
fn faithful_cosmetic_differs_from_faithful_in_the_cosmetic_and_sampling_namespaces() {
	let faithful = under("faithful");
	let player = under("faithful-cosmetic");
	let differing: Vec<&str> = faithful
		.switches()
		.iter()
		.zip(player.switches())
		.filter(|(a, b)| a.value != b.value)
		.map(|(a, _)| a.decl.slug)
		.collect();
	assert_eq!(differing, ["fix-delta-glare", "fix-stray-pixels"]);
	assert_eq!(player.value("fix-stray-pixels"), Some(true));
	assert_eq!(player.value("fix-delta-glare"), Some(true));
}

#[test]
fn the_player_default_is_faithful_cosmetic() {
	let settings = load(&sample_registry(), None, NO_PAIRS).unwrap();
	assert_eq!(settings.profile(), Some("faithful-cosmetic"));
	assert_eq!(settings, under("faithful-cosmetic"));
}

#[test]
fn explain_names_the_rule_that_decided() {
	let player = under("faithful-cosmetic");
	let text = player.explain("fix-stray-pixels").unwrap();
	assert!(text.contains("fix-stray-pixels (Q905) = true"), "{text}");
	assert!(
		text.contains("profile faithful-cosmetic excludes `faithful.render.cosmetic`"),
		"{text}"
	);
	let text = player.explain("quirk-beta-bleed").unwrap();
	assert!(
		text.contains("profile faithful-cosmetic includes `faithful`"),
		"{text}"
	);
	let text = under("clean").explain("quirk-beta-bleed").unwrap();
	assert!(text.contains("no include covers"), "{text}");
	assert!(player.explain("nonsense").is_none());
}

#[test]
fn list_has_one_line_per_switch_with_restart_note() {
	let list = under("faithful").list();
	assert_eq!(list.lines().count(), 7);
	let glare = list
		.lines()
		.find(|l| l.starts_with("fix-delta-glare"))
		.unwrap();
	assert!(
		glare.contains("Q904")
			&& glare.contains("client-local")
			&& glare.contains("restart required"),
		"{glare}"
	);
}

#[test]
fn an_extra_is_off_in_every_profile_until_someone_turns_it_on() {
	use pz_settings::SwitchKind;
	assert!(!SwitchKind::Extra.faithful_value() && !SwitchKind::Extra.clean_value());
	assert!(SwitchKind::Fix.clean_value() && SwitchKind::Cosmetic.clean_value());
	assert!(!SwitchKind::Quirk.clean_value());
}
