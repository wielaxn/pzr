//! The scene's question: whether the held canvas still holds the picture of a camera. With no GPU and no canvas held, the answer is
//! that it does not, and the exact picture of the window comes with it.

use std::path::Path;
use std::sync::{Arc, RwLock};

use pz_render_shared::ecs::SharedWorld;
use pz_render_shared::projection::FollowedPosition;
use pz_render_shared::scene::Facing;
use pz_render_shared::view::{FrameMaker, Lighting, ViewDescription};
use pz_world::FlatWorld;
use pz_world::fake::flat_catalog;

#[test]
fn with_no_canvas_held_the_canvas_does_not_hold_the_picture() {
	let view = ViewDescription {
		player: 0,
		camera: FollowedPosition {
			x: 100.5,
			y: 200.5,
			level: 0.0,
		},
		facing: Facing::South,
		zoom: 1.0,
		target_size: (640, 360),
		lighting: Lighting::Off,
		character_place: None,
		pose_serial: 0,
		flagged: None,
	};
	let world: SharedWorld =
		Arc::new(RwLock::new(FlatWorld::new(flat_catalog(&[("grass_0", &[], &[])]))));
	let mut maker = FrameMaker::open(Path::new("/nonexistent-install"));
	let (exact, holds) = maker.check_canvas(&view, &world).unwrap();
	assert!(!holds);
	assert_eq!(exact.window, view.picture_area());
	assert!(maker.held_canvas().is_none());
}
