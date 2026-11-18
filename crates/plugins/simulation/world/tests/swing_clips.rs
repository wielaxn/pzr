//! The sprites of the install that swing when their object is toggled (spec render/object-animations OA1, OA3): 284 sprites, the clip of 0.4583 s
//! on the meshes of the standard doors and 0.5 s on the gates, the bathroom doors and the pair doors.

use pz_probe_kit::config::oracle_install;
use pz_world::SwingClips;

/// Standard doors (36 each of west and north, closed and open, in two sheets), pair doors, gates and the metal and shack doors (spec OA1).
const SWINGING_SPRITES: usize = 284;
const SHORT_CLIP: f32 = 2200.0 / 4800.0;
const LONG_CLIP: f32 = 0.5;

fn clips() -> Option<SwingClips> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install");
		return None;
	};
	Some(SwingClips::open(&install))
}

#[test]
fn the_install_has_284_swinging_sprites() {
	let Some(clips) = clips() else {
		return;
	};
	assert_eq!(clips.len(), SWINGING_SPRITES);
}

// spec: OA3, OA-M1, OA-M2: the clip lengths of the sprites the stock run toggled.
#[test]
fn the_clip_lengths_are_those_of_the_stock_run() {
	let Some(clips) = clips() else {
		return;
	};
	for (sprite, length) in [
		("fixtures_doors_01_44", SHORT_CLIP),
		("fixtures_doors_01_46", SHORT_CLIP),
		("fixtures_doors_01_45", SHORT_CLIP),
		("fixtures_doors_01_16", SHORT_CLIP),
		("fixtures_doors_02_4", SHORT_CLIP),
		("carpentry_01_48", SHORT_CLIP),
		("fixtures_doors_fences_01_12", LONG_CLIP),
		("fixtures_doors_fences_01_16", LONG_CLIP),
		("fixtures_bathroom_01_48", LONG_CLIP),
	] {
		let seconds = clips.seconds_of(sprite).unwrap_or_else(|| panic!("{sprite} swings"));
		assert!((seconds - length).abs() < 1e-4, "{sprite}: {seconds}");
	}
	assert_eq!(clips.seconds_of("fixtures_windows_01_0"), None);
}
