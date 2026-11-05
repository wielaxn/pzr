//! Nesting, include and exclude ordering, specificity and overrides, on the invented registry.

mod common;

use common::*;
use pz_settings::{Layer, Profile, Reason, load, resolve};

fn value(settings: &pz_settings::ResolvedSettings, switch: &pz_settings::SwitchDecl) -> bool {
	settings
		.value(switch.slug)
		.expect("switch is in the registry")
}

#[test]
fn an_include_covers_everything_below_it() {
	let registry = sample_registry();
	let mut layer = Layer::empty("test");
	layer.profile = Some("clean".into());
	layer.include = vec!["faithful.sim".into()];
	let settings = resolve(&registry, &[], &[layer]).unwrap();
	assert!(value(&settings, &COMBAT));
	assert!(value(&settings, &MELEE));
	assert!(value(&settings, &LOOT));
	assert!(
		!value(&settings, &LAG),
		"net is not under sim: clean value (quirk off)"
	);
	assert!(value(&settings, &DATA), "a fix outside every include is on");
}

#[test]
fn the_deeper_namespace_wins_whatever_the_order() {
	let registry = sample_registry();
	for (include, exclude) in [
		(vec!["faithful"], vec!["faithful.sim.combat"]),
		(vec!["faithful.sim.combat"], vec![]),
	] {
		let mut layer = Layer::empty("test");
		layer.profile = Some("clean".into());
		layer.include = include.iter().map(|s| s.to_string()).collect();
		layer.exclude = exclude.iter().map(|s| s.to_string()).collect();
		let settings = resolve(&registry, &[], &[layer]).unwrap();
		let combat_is_excluded = !exclude.is_empty();
		assert_eq!(value(&settings, &COMBAT), !combat_is_excluded);
		assert_eq!(
			value(&settings, &MELEE),
			!combat_is_excluded,
			"melee is below combat"
		);
		assert_eq!(
			value(&settings, &LOOT),
			exclude.len() == 1,
			"loot only in the whole-tree include"
		);
	}
}

#[test]
fn include_below_an_exclude_wins_again() {
	let registry = sample_registry();
	let mut layer = Layer::empty("test");
	layer.profile = Some("faithful".into());
	layer.exclude = vec!["faithful.sim.combat".into()];
	layer.include = vec!["faithful.sim.combat.melee".into()];
	let settings = resolve(&registry, &[], &[layer]).unwrap();
	assert!(!value(&settings, &COMBAT));
	assert!(value(&settings, &MELEE));
	let melee = settings.get(MELEE.slug).unwrap();
	assert!(
		matches!(&melee.reason, Reason::Rule { rule } if rule.namespace == "faithful.sim.combat.melee")
	);
}

#[test]
fn an_equally_deep_rule_from_a_later_layer_wins() {
	let registry = sample_registry();
	let (profiles, layers) = pz_settings::load_layers(
		Some("profile = \"faithful-cosmetic\"\ninclude = [\"faithful.render.cosmetic\"]\n"),
		NO_PAIRS,
	)
	.unwrap();
	let settings = resolve(&registry, &profiles, &layers).unwrap();
	assert!(
		!value(&settings, &STRAYS),
		"the file include beats the profile exclude on the same namespace"
	);
}

#[test]
fn one_list_that_includes_and_excludes_a_namespace_is_refused() {
	let registry = sample_registry();
	let mut layer = Layer::empty("test");
	layer.include = vec!["faithful.net".into()];
	layer.exclude = vec!["faithful.net".into()];
	let error = resolve(&registry, &[], &[layer]).unwrap_err();
	assert!(
		error.to_string().contains("both includes and excludes"),
		"{error}"
	);
}

#[test]
fn a_switch_override_beats_every_rule_and_says_so() {
	let registry = sample_registry();
	let settings = load(
		&registry,
		Some("profile = \"faithful\"\n[switches]\nquirk-gamma-loot = false\n"),
		&["fix-delta-glare=true"],
	)
	.unwrap();
	assert!(!value(&settings, &LOOT));
	assert!(value(&settings, &SAMPLING));
	let reason = &settings.get(SAMPLING.slug).unwrap().reason;
	assert_eq!(
		*reason,
		Reason::Override {
			origin: "command line".into()
		}
	);
}

#[test]
fn the_command_line_beats_the_file_beats_the_default() {
	let registry = sample_registry();
	let file = "[switches]\nquirk-zeta-lag = false\nquirk-gamma-loot = false\n";
	let settings = load(&registry, Some(file), &["quirk-gamma-loot=true"]).unwrap();
	assert!(
		!value(&settings, &LAG),
		"file beats the default (faithful-cosmetic: on)"
	);
	assert!(value(&settings, &LOOT), "command line beats the file");
	assert!(
		value(&settings, &COMBAT),
		"untouched switches keep the default"
	);
}

#[test]
fn choosing_a_profile_drops_the_lower_layers_lists_and_overrides() {
	let registry = sample_registry();
	let file = "include = [\"faithful.net\"]\n[switches]\nquirk-gamma-loot = true\nfix-eta-parse = false\n";
	let settings = load(&registry, Some(file), &["profile=clean"]).unwrap();
	assert_eq!(settings.profile(), Some("clean"));
	for switch in settings.switches() {
		assert_eq!(
			switch.value,
			switch.decl.kind.clean_value(),
			"{}",
			switch.decl.slug
		);
	}
}

#[test]
fn a_profile_defined_in_the_file_is_chosen_by_name() {
	let registry = sample_registry();
	let file = "profile = \"competitive\"\n[profiles.competitive]\ninclude = [\"faithful\"]\nexclude = [\"faithful.render\"]\n";
	let settings = load(&registry, Some(file), NO_PAIRS).unwrap();
	assert_eq!(settings.profile(), Some("competitive"));
	assert!(value(&settings, &COMBAT));
	assert!(
		value(&settings, &SAMPLING),
		"render is excluded: the fix is on"
	);
	assert!(value(&settings, &STRAYS));
}

#[test]
fn profiles_are_data_so_a_profile_value_works_without_the_file() {
	let registry = sample_registry();
	let mine = Profile::new("mine", &["faithful.net"], &[]);
	let mut layer = Layer::empty("test");
	layer.profile = Some("mine".into());
	let settings = resolve(&registry, &[mine], &[layer]).unwrap();
	assert!(value(&settings, &LAG));
	assert!(!value(&settings, &COMBAT));
}
