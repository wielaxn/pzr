//! Unknown names, duplicates and parse errors are errors with a message, never panics.

mod common;

use common::*;
use pz_settings::{Registry, SettingsError, SwitchDecl, load};

fn error_text<S: AsRef<str>>(file: Option<&str>, pairs: &[S]) -> String {
	load(&sample_registry(), file, pairs)
		.unwrap_err()
		.to_string()
}

#[test]
fn an_unknown_namespace_is_named_with_its_origin() {
	let text = error_text(Some("include = [\"faithful.simm\"]"), common::NO_PAIRS);
	assert!(text.contains("unknown namespace `faithful.simm`"), "{text}");
	assert!(text.contains("settings file"), "{text}");
	let text = error_text(None, &["exclude=nowhere"]);
	assert!(text.contains("command line"), "{text}");
}

#[test]
fn an_unknown_switch_is_refused_and_ids_are_not_aliases() {
	let text = error_text(Some("[switches]\nquirk-nonsense = true"), common::NO_PAIRS);
	assert!(text.contains("unknown switch `quirk-nonsense`"), "{text}");
	let text = error_text(None, &["Q901=true"]);
	assert!(text.contains("Q901"), "{text}");
}

#[test]
fn an_unknown_profile_is_refused() {
	let text = error_text(Some("profile = \"purist\""), common::NO_PAIRS);
	assert!(text.contains("unknown profile `purist`"), "{text}");
}

#[test]
fn a_file_cannot_reuse_a_built_in_profile_name() {
	let text = error_text(Some("[profiles.faithful]\ninclude = []"), common::NO_PAIRS);
	assert!(text.contains("`faithful` is already taken"), "{text}");
}

#[test]
fn a_custom_profile_with_a_bad_namespace_is_refused_even_when_unused() {
	let text = error_text(
		Some("[profiles.mine]\ninclude = [\"faithful.zzz\"]"),
		common::NO_PAIRS,
	);
	assert!(text.contains("faithful.zzz"), "{text}");
}

#[test]
fn parse_errors_do_not_panic() {
	for file in [
		"profile = [",
		"[switches]\nquirk-alpha-swing = 3",
		"{{{{",
		"\u{ffff}",
	] {
		assert!(matches!(
			load(&sample_registry(), Some(file), common::NO_PAIRS),
			Err(SettingsError::BadSettingsFile(_))
		));
	}
	for pair in ["=", "a", "quirk-alpha-swing=2", "profile="] {
		assert!(matches!(
			load(&sample_registry(), None, &[pair]),
			Err(SettingsError::BadOverride { .. })
		));
	}
}

fn declared(registry_id: &'static str, slug: &'static str, namespace: &'static str) -> SwitchDecl {
	SwitchDecl {
		registry_id,
		slug,
		namespace,
		..COMBAT
	}
}

#[test]
fn duplicate_ids_and_slugs_are_rejected_across_owners() {
	let same_id = [declared("Q901", "quirk-other", "faithful.sim")];
	let error = Registry::new(&[SIM_OWNER, &same_id]).unwrap_err();
	assert_eq!(
		error,
		SettingsError::DuplicateSwitchId { id: "Q901".into() }
	);
	let same_slug = [declared("Q950", "quirk-alpha-swing", "faithful.sim")];
	let error = Registry::new(&[SIM_OWNER, &same_slug]).unwrap_err();
	assert!(matches!(error, SettingsError::DuplicateSwitchSlug { .. }));
}

#[test]
fn a_part_of_a_row_may_carry_a_letter_after_the_number() {
	let parts = [
		declared("Q081a", "quirk-part-a", "faithful.sim"),
		declared("Q081b", "quirk-part-b", "faithful.sim"),
	];
	assert!(Registry::new(&[&parts]).is_ok());
	for bad in ["Q081A", "Q081ab", "Qa", "Q"] {
		let decl = declared(bad, "quirk-x", "faithful.sim");
		assert!(Registry::new(&[&[decl]]).is_err(), "{bad}");
	}
}

#[test]
fn malformed_declarations_are_rejected() {
	let cases = [
		declared("901", "quirk-x", "faithful.sim"),
		declared("Q950", "Quirk X", "faithful.sim"),
		declared("Q950", "quirk-x", "faithful..sim"),
	];
	for bad in &cases {
		let error = Registry::new(&[std::slice::from_ref(bad)]).unwrap_err();
		assert!(
			matches!(error, SettingsError::MalformedName { .. }),
			"{error}"
		);
	}
	let outside = declared("Q950", "quirk-x", "enhanced.sim");
	let error = Registry::new(&[&[outside]]).unwrap_err();
	assert!(matches!(error, SettingsError::SwitchOutsideRoot { .. }));
}

#[test]
fn an_empty_registry_still_resolves_the_built_in_profiles() {
	let registry = Registry::new(&[]).unwrap();
	let settings = load(&registry, None, common::NO_PAIRS).unwrap();
	assert!(settings.switches().is_empty());
}

#[test]
fn a_namespace_that_only_an_owner_declares_is_valid() {
	let registry = sample_registry();
	assert!(registry.has_namespace("faithful.sim.combat.melee"));
	assert!(
		registry.has_namespace("faithful.sim.combat"),
		"the parent of a leaf is valid"
	);
	assert!(load(&registry, None, &["include=faithful.sim.combat.melee"]).is_ok());
}
