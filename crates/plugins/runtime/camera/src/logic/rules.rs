//! The camera's quirks as switches (`docs/design/engine-settings.md`, registry rows in `docs/parity/fixes.md`).
//!
//! A switch of kind `Quirk` reproduces the stock behaviour when on. The player default profile (`faithful-cosmetic`) and `faithful` have
//! them on; `clean` has them off. The switch of kind `Cosmetic` is on in `faithful-cosmetic` and `clean`, off in `faithful`.
pub use crate::types::camera_rules::CameraRules;

use pz_settings::{SwitchDecl, SwitchKind, SwitchScope};

/// Q280: the pan rates count the wall clock in whole milliseconds.
pub const PAN_CLOCK: &str = "quirk-camera-pan-clock";
/// Q281: a window wider than at world load reports a smaller zoom, so it shows the same world area as at load.
pub const WIDE_WINDOW_ZOOM: &str = "quirk-camera-wide-window-zoom";

/// Q346: the wheel does not zoom the camera while the pointer is over any interface element or the Escape menu.
pub const NO_WHEEL_ZOOM_OVER_INTERFACE: &str = "extra-no-wheel-zoom-over-interface";

const fn camera_switch(
	registry_id: &'static str,
	slug: &'static str,
	namespace: &'static str,
	description: &'static str,
) -> SwitchDecl {
	SwitchDecl {
		registry_id,
		slug,
		namespace,
		kind: SwitchKind::Quirk,
		description,
		scope: SwitchScope::ClientLocal,
		restart_required: false,
	}
}

const NO_WHEEL_ZOOM_SWITCH: SwitchDecl = SwitchDecl {
	registry_id: "Q346",
	slug: NO_WHEEL_ZOOM_OVER_INTERFACE,
	namespace: "faithful.render.cosmetic.no-wheel-zoom-over-interface",
	kind: SwitchKind::Cosmetic,
	description: "The mouse wheel never zooms the camera while the pointer is over an interface element (a pane, a window, a menu) or the Escape menu: the turn only scrolls the pane. The original zooms over the character window, the collapsed panes, the hotbar and the Escape menu.",
	scope: SwitchScope::ClientLocal,
	restart_required: false,
};

/// Every camera switch, as the camera declares them to the registry.
pub const CAMERA_SWITCHES: &[SwitchDecl] = &[
	camera_switch(
		"Q280",
		PAN_CLOCK,
		"faithful.camera.pan-clock",
		"The view slides toward the mouse and back at a rate counted in whole milliseconds of the wall clock, so at a high frame rate the steps alternate between longer and shorter ones, as in the original. Off: every step is as long as the frame took.",
	),
	camera_switch(
		"Q281",
		WIDE_WINDOW_ZOOM,
		"faithful.camera.zoom-load-size",
		"A window made wider than it was when the world loaded shows the same area of the world as at load, magnified, as in the original. Off: a wider window shows more of the world at the same zoom.",
	),
	NO_WHEEL_ZOOM_SWITCH,
];

#[cfg(test)]
mod tests {
	use pz_settings::{Registry, load};

	use super::*;

	fn rules_of(
		profile: &str,
		overrides: &[&str],
	) -> CameraRules {
		let registry =
			Registry::new(&[CAMERA_SWITCHES]).expect("the camera declarations are well formed");
		let mut pairs = vec![format!("profile={profile}")];
		pairs.extend(overrides.iter().map(|pair| (*pair).to_owned()));
		CameraRules::from_settings(&load(&registry, None, &pairs).expect("settings"))
	}

	#[test]
	fn the_faithful_profiles_keep_the_stock_camera_and_clean_drops_the_quirks() {
		assert_eq!(rules_of("faithful", &[]), CameraRules::FAITHFUL);
		assert_eq!(
			rules_of("faithful-cosmetic", &[]),
			CameraRules {
				no_zoom_over_interface: true,
				..CameraRules::FAITHFUL
			}
		);
		assert_eq!(rules_of("clean", &[]), CameraRules::CLEAN);
	}

	#[test]
	fn the_wheel_zooms_over_the_interface_only_in_the_faithful_profile() {
		assert!(!rules_of("faithful", &[]).no_zoom_over_interface);
		assert!(rules_of("faithful-cosmetic", &[]).no_zoom_over_interface);
		assert!(
			!rules_of("faithful-cosmetic", &["extra-no-wheel-zoom-over-interface=false"])
				.no_zoom_over_interface
		);
		assert!(
			rules_of("faithful", &["extra-no-wheel-zoom-over-interface=true"])
				.no_zoom_over_interface
		);
	}

	#[test]
	fn each_switch_turns_one_quirk_off() {
		let rules = rules_of("faithful", &["quirk-camera-pan-clock=false"]);
		assert!(!rules.pan_clock_in_whole_milliseconds && rules.zoom_scaled_for_wide_windows);
		let rules = rules_of("faithful", &["quirk-camera-wide-window-zoom=false"]);
		assert!(rules.pan_clock_in_whole_milliseconds && !rules.zoom_scaled_for_wide_windows);
	}

	#[test]
	fn the_camera_declarations_are_unique_beside_the_renderer_s() {
		let merged = Registry::new(&[CAMERA_SWITCHES]).expect("ok");
		assert_eq!(merged.switches().len(), 3);
	}
}
