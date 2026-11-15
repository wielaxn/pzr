//! The polygon cast for one camera: from the character's exact place and the direction he looks in, over the casters read around the picture. Track P.
//!
//! A host that shows a held canvas casts it here for every pass, with the camera of that pass and the character's place in it, and puts the mask
//! over the part it shows (the canvas itself holds no polygon), so the shadow stands where the character stands and moves with him.

use std::sync::Arc;

use pz_vision::ecs::resources::player_looks::PlayerLook;
use pz_vision::{
	ConeState, LookDirection, ViewShape, ViewerState, VisionTunables, cone_cosine_threshold,
};
use pz_world::SquarePos;

use super::casters::ShadowCasters;
use super::geometry::{Cone, shadow_triangles};
use super::raster::VisionShadow;
use super::{ALPHA_PER_OPACITY_STEP, Triangle};
use crate::projection::Camera;
use crate::types::vision_casters::VisionCasters;
use crate::view::ViewDescription;

/// Where the character stands and which way he looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Looker {
	pub position: (f64, f64),
	pub level: i32,
	/// The direction he looks in, a unit vector on the map (north is minus y).
	pub look: (f64, f64),
}

impl Looker {
	/// The player's look of this update as the vision plugin publishes it (`PlayerLooks`, written once per update after the flags are worked out): the
	/// polygon's axis is the unlagged look and its place the unlagged position, while the flags and the seen memory follow the lagged view (V37 f). The
	/// cone's width is the settled one, as for a look given as a plain direction.
	pub fn from_player_look(
		look: &PlayerLook,
		level: i32,
	) -> Looker {
		Looker {
			position: (look.position.x, look.position.y),
			level,
			look: (look.look.x, look.look.y),
		}
	}
}

/// The picture the polygon is cast over: the world picture's camera, the window it is scaled to, the zoom and the black's strength.
#[derive(Debug, Clone, Copy)]
pub struct PolygonPicture<'a> {
	pub camera: &'a Camera,
	pub window: (u32, u32),
	pub zoom: f64,
	/// The steps of the client option `viewConeOpacity`.
	pub view_cone_opacity: f32,
}

/// The direction the cone is centred on and the smallest cosine of the angle from it inside the cone, for a character on foot who has looked in
/// `look` long enough for his cone to settle (the cone a player settles to with the default stats).
pub fn cone_of_look(looker: &Looker) -> Cone {
	let square = SquarePos::new(
		looker.position.0.floor() as i32,
		looker.position.1.floor() as i32,
		looker.level,
	);
	let mut viewer = ViewerState::on_foot(Default::default(), square);
	viewer.position.x = looker.position.0;
	viewer.position.y = looker.position.1;
	viewer.look = LookDirection {
		x: looker.look.0,
		y: looker.look.1,
	};
	let tunables = VisionTunables::default();
	let mut cone = ConeState::default();
	cone.settle(&viewer, &tunables.cone);
	let shape = ViewShape::of(&viewer, &cone, &tunables);
	Cone {
		axis: (shape.axis.x, shape.axis.y),
		cosine_threshold: cone_cosine_threshold(shape.cone_degrees, &tunables.cone),
	}
}

/// The triangles of the polygon on the map for `looker`.
pub fn polygon_triangles(
	looker: &Looker,
	casters: &ShadowCasters,
) -> Vec<Triangle> {
	shadow_triangles(looker.position, casters, cone_of_look(looker))
}

/// The polygon's mask over `picture`, from `looker` and what blocks his sight.
pub fn cast_polygon(
	looker: &Looker,
	casters: &ShadowCasters,
	picture: &PolygonPicture<'_>,
) -> VisionShadow {
	VisionShadow::draw(
		&polygon_triangles(looker, casters),
		picture.camera,
		looker.level,
		picture.window,
		picture.zoom,
		ALPHA_PER_OPACITY_STEP * picture.view_cone_opacity,
	)
}

/// The polygon of a view as a scene shows it: [`polygon_for_view_looking`] with the view's eight-way facing as the look.
pub fn polygon_for_view(
	view: &ViewDescription,
	read: &VisionCasters,
) -> Option<Arc<VisionShadow>> {
	polygon_for_view_looking(view, read, None)
}

/// The polygon of a view as the host shows it: cast from the place the view's character stands at, looking the way `look` says (the played
/// character's look vector of the frame, a unit vector on the map) or, with none, the way the view's eight-way facing says, over the casters read on
/// the level it stands on. `None` when the view has no character, draws no light, or the casters were read on another level (a new answer brings the
/// right ones).
pub fn polygon_for_view_looking(
	view: &ViewDescription,
	read: &VisionCasters,
	look: Option<(f64, f64)>,
) -> Option<Arc<VisionShadow>> {
	if !view.has_character() || view.lighting.is_off() {
		return None;
	}
	let place = view.character_place.unwrap_or(view.camera);
	let level = place.level.floor() as i32;
	if level != read.level {
		return None;
	}
	let looker = Looker {
		position: (place.x, place.y),
		level,
		look: look.unwrap_or_else(|| view.facing.direction()),
	};
	let camera = view.projection_camera().world_picture();
	let picture = PolygonPicture {
		camera: &camera,
		window: view.target_size,
		zoom: view.zoom,
		view_cone_opacity: read.view_cone_opacity,
	};
	Some(cast_polygon(&looker, &read.casters, &picture).shared())
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::scene::Facing;
	use crate::world::cutaway::Player;
	use crate::world::player_cone;

	#[test]
	fn the_cone_of_a_facing_is_the_one_the_flags_of_the_player_use() {
		for facing in [Facing::North, Facing::East, Facing::South, Facing::West] {
			let player = Player {
				x: 10.5,
				y: 20.5,
				level: 0,
				facing,
				flagged: None,
			};
			let (axis, threshold) = player_cone(&player);
			let looker = Looker {
				position: (player.x, player.y),
				level: 0,
				look: facing.direction(),
			};
			let cone = cone_of_look(&looker);
			assert_eq!((cone.axis, cone.cosine_threshold), (axis, threshold));
		}
	}

	#[test]
	fn the_polygon_follows_the_unlagged_look_of_the_update_and_not_the_lagged_view() {
		use pz_vision::{LookDirection, ViewMoment, ViewPoint};
		let moment = |x: f64, y: f64| ViewMoment {
			position: ViewPoint {
				x: 10.5,
				y: 20.5,
			},
			axis: LookDirection {
				x,
				y,
			},
			cone_degrees: 120.0,
		};
		let published = PlayerLook {
			position: ViewPoint {
				x: 10.9,
				y: 20.2,
			},
			look: LookDirection {
				x: 1.0,
				y: 0.0,
			},
			// the flags still follow a look a few updates old: facing south
			flagged: moment(0.0, 1.0),
		};
		let looker = Looker::from_player_look(&published, 0);
		assert_eq!(looker.position, (10.9, 20.2));
		assert_eq!(cone_of_look(&looker).axis, (1.0, 0.0), "the axis is the look of this update");
	}

	#[test]
	fn a_look_between_two_facings_turns_the_cone_with_it() {
		let at = |look| Looker {
			position: (10.5, 20.5),
			level: 0,
			look,
		};
		let ahead = cone_of_look(&at((0.0, -1.0)));
		let turned = cone_of_look(&at((0.6, -0.8)));
		assert_ne!(ahead.axis, turned.axis);
		assert!((turned.axis.0 - 0.6).abs() < 0.2, "the axis follows the look, not the facing");
	}
}
