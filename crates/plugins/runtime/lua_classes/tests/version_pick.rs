//! Which API view a mod loads under, from its version window (`mod.info` `versionMin` and `versionMax`).

use pz_lua_classes::profile::{Layer, Pick, Profile, VersionWindow, known_profiles, pick_profile};
use pz_lua_classes::versions::{BASE_VERSION, surface_file_of, version_text};

fn profiles() -> Vec<Profile> {
	vec![Profile::new(42_025, Vec::new()), Profile::new(42_023, Vec::new())]
}

fn chosen(
	window: VersionWindow,
	layer: Layer,
) -> Option<i32> {
	match pick_profile(window, &profiles(), layer) {
		Pick::Profile(profile) => Some(profile.version),
		Pick::Base | Pick::Unavailable => None,
	}
}

fn is_base(
	window: VersionWindow,
	layer: Layer,
) -> bool {
	matches!(pick_profile(window, &profiles(), layer), Pick::Base)
}

fn is_unavailable(
	window: VersionWindow,
	layer: Layer,
) -> bool {
	matches!(pick_profile(window, &profiles(), layer), Pick::Unavailable)
}

#[test]
fn a_window_that_holds_the_base_loads_as_the_base_whatever_the_layer_says() {
	for layer in [Layer::Off, Layer::On] {
		assert!(is_base(VersionWindow::default(), layer));
		assert!(is_base(VersionWindow::new(Some(42_000), None), layer));
		assert!(is_base(VersionWindow::new(Some(BASE_VERSION), Some(BASE_VERSION)), layer));
		assert!(is_base(VersionWindow::new(Some(42_013), Some(42_030)), layer));
	}
}

#[test]
fn with_the_layer_off_a_mod_of_a_newer_patch_is_unavailable_as_in_the_stock() {
	assert!(is_unavailable(VersionWindow::new(Some(42_023), None), Layer::Off));
	assert!(is_unavailable(VersionWindow::new(Some(42_000), Some(42_021)), Layer::Off));
}

#[test]
fn with_the_layer_on_the_lowest_profile_inside_the_window_is_chosen() {
	assert_eq!(chosen(VersionWindow::new(Some(42_023), None), Layer::On), Some(42_023));
	assert_eq!(chosen(VersionWindow::new(Some(42_024), None), Layer::On), Some(42_025));
	assert_eq!(chosen(VersionWindow::new(Some(42_023), Some(42_024)), Layer::On), Some(42_023));
}

#[test]
fn a_window_no_profile_and_not_the_base_fits_is_unavailable() {
	assert!(is_unavailable(VersionWindow::new(Some(42_026), None), Layer::On));
	assert!(is_unavailable(VersionWindow::new(Some(42_000), Some(42_011)), Layer::On));
}

#[test]
fn a_profile_is_for_a_newer_patch_than_the_base_and_each_patch_has_one() {
	let known = known_profiles();
	let mut versions: Vec<i32> = known.iter().map(|p| p.version).collect();
	assert!(versions.iter().all(|v| *v > BASE_VERSION), "only patches newer than the base");
	versions.sort_unstable();
	versions.dedup();
	assert_eq!(versions.len(), known.len(), "two profiles for one patch");
}

#[test]
fn a_patch_has_a_text_and_a_surface_list_file_of_its_own() {
	assert_eq!(version_text(42_024), "42.24");
	assert_eq!(surface_file_of(42_024), "surface-42.24.txt");
	assert_eq!(Profile::new(42_030, Vec::new()).label(), "42.30");
}
