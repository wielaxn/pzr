//! A view whose camera is panned away from the played character: the picture is centred on the camera, the character and the rules that
//! follow the player stay where the player stands.

use std::path::Path;
use std::sync::{Arc, RwLock};

use pz_render_shared::ecs::SharedWorld;
use pz_render_shared::frame::{PictureMap, Placement, player_of, viewpoint_of};
use pz_render_shared::projection::FollowedPosition;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::scene::{Facing, Shot};
use pz_render_shared::view::{FrameMaker, Lighting, ViewDescription};
use pz_world::FlatWorld;
use pz_world::fake::flat_catalog;

const CHARACTER: FollowedPosition = FollowedPosition {
	x: 100.5,
	y: 200.5,
	level: 0.0,
};

fn view(camera: FollowedPosition) -> ViewDescription {
	ViewDescription {
		player: 0,
		camera,
		facing: Facing::East,
		zoom: 1.0,
		target_size: (640, 360),
		lighting: Lighting::Off,
		character_place: Some(CHARACTER),
		pose_serial: 0,
		flagged: None,
	}
}

fn capsule_of(map: &PictureMap) -> &Placement {
	map.placements
		.iter()
		.find(|p| p.image.name.starts_with("pzr_placeholder_character"))
		.expect("the capsule is in the picture")
}

fn map_of(camera: FollowedPosition) -> PictureMap {
	let world: SharedWorld =
		Arc::new(RwLock::new(FlatWorld::new(flat_catalog(&[("grass_0", &[], &[])]))));
	let mut maker = FrameMaker::open(Path::new("/nonexistent-install"));
	maker.set_rules(RenderRules {
		placeholder_character: true,
		..RenderRules::FAITHFUL
	});
	maker.map_of(&view(camera), &world)
}

/// The capsule stays on the character's world place and moves on the screen against the pan: a camera three squares east and two north
/// of the character puts the character 64 * (3 - -2) = 320 pixels left of the window's middle and 32 * (3 + -2) = 32 pixels above it.
#[test]
fn the_capsule_stays_on_the_character_and_moves_on_screen_against_the_pan() {
	let centred = map_of(CHARACTER);
	let panned_camera = FollowedPosition {
		x: CHARACTER.x + 3.0,
		y: CHARACTER.y - 2.0,
		level: 0.0,
	};
	let panned = map_of(panned_camera);
	let (a, b) = (capsule_of(&centred), capsule_of(&panned));
	let world = |p: &Placement, map: &PictureMap| (p.left + map.area.left, p.top + map.area.top);
	let (wa, wb) = (world(a, &centred), world(b, &panned));
	assert!(
		(wa.0 - wb.0).abs() <= 1 && (wa.1 - wb.1).abs() <= 1,
		"world pixels {wa:?} against {wb:?}"
	);
	let (dx, dy) = (b.left - a.left, b.top - a.top);
	assert!((dx + 320).abs() <= 1 && (dy + 32).abs() <= 1, "screen shift ({dx}, {dy})");
	assert_eq!(centred.placements.len(), panned.placements.len());
}

/// The cut-away walls and the field of view read the player's place: a pan does not change them.
#[test]
fn the_player_the_rules_read_is_the_character_whatever_the_pan() {
	let panned_camera = FollowedPosition {
		x: CHARACTER.x + 7.0,
		y: CHARACTER.y + 4.0,
		level: 0.0,
	};
	let (centred, panned) =
		(Shot::for_view(&view(CHARACTER)), Shot::for_view(&view(panned_camera)));
	let (a, b) = (player_of(&centred), player_of(&panned));
	assert_eq!((a.x, a.y, a.level, a.facing), (b.x, b.y, b.level, b.facing));
	assert_eq!((a.x, a.y), (CHARACTER.x, CHARACTER.y));
	let (va, vb) = (viewpoint_of(&centred), viewpoint_of(&panned));
	assert_eq!((va.x, va.y, va.level), (vb.x, vb.y, vb.level));
	assert_eq!(panned.view_centre, Some((panned_camera.x, panned_camera.y)));
}

/// Without a pan the view centre is the character's place: the description is what it was before the two were told apart.
#[test]
fn a_view_with_no_character_place_stands_the_player_at_the_camera() {
	let mut no_character = view(CHARACTER);
	no_character.character_place = None;
	let shot = Shot::for_view(&no_character);
	assert_eq!(shot.view_centre, None);
	assert_eq!(player_of(&shot).x, CHARACTER.x);
}
