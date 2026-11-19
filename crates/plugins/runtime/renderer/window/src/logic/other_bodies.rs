//! The bodies of the game's world besides the played character's (zombies and other people): what each is made of, and where each stands in the part of
//! the world a pass shows.
//!
//! The canvases leave these bodies out. The window draws them over the part of the canvas each pass shows, at the place and in the pose the game gave,
//! hidden by the canvas's nearer sprites, the same way it draws the played body while the camera moves.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use pz_render_shared::character_model::{BodyPlacement, BodySex, CharacterLook};
use pz_render_shared::ecs::resources::character_models::CharacterModels;
use pz_render_shared::ecs::systems::collect_character_models::ground_shadow;
use pz_render_shared::frame::WorldRect;
use pz_render_shared::types::body_to_draw::BodyToDraw;
use pz_render_shared::types::other_body::OtherBody;
use pz_render_shared::types::posed_body::PosedBody;

use crate::logic::body_at_show::{
	body_with_pose_for_pass, placement_of_body, placement_of_body_at_window_scale,
};

/// How far outside the part a body's feet may stand and the body still be drawn, in pixels of the zoom-1 picture: a body is about 200 pixels tall and
/// 100 wide, so a margin of this size keeps every body that reaches into the part and leaves the far ones out.
const DRAWN_MARGIN: f32 = 400.0;
/// The light the ground shadow of a body is made for: the body is fully lit.
const FULL_LIGHT: f32 = 1.0;
/// The height above the floor the shadow is made for: the template stands on the floor.
const ON_THE_FLOOR: f32 = 0.0;

/// The meshes of a look and sex, as the models loaded them.
struct Made {
	/// Held so the look's address is not used by another look while the entry stands.
	_look: Option<Arc<CharacterLook>>,
	template: Option<BodyToDraw>,
}

/// A body of the list, with what it is drawn from (none when the install has no model for it).
struct Shown {
	body: OtherBody,
	template: Option<BodyToDraw>,
}

/// The list the game gave and the meshes made for its looks, kept from pass to pass: a look is loaded once, when a body first has it.
// pzr:dev D1513 the bodies of the game besides the played one are drawn by the window over each pass's part of the canvas, at the place and in the pose of the game's last update (no blend between updates), hidden by the canvas's nearer sprites, fully lit; the stock lights a body by its square
#[derive(Default)]
pub struct OtherBodies {
	models: Option<CharacterModels>,
	made: HashMap<(usize, BodySex), Made>,
	shown: Vec<Shown>,
}

impl OtherBodies {
	/// Takes the game's list. The meshes of a look no body has any more are let go; a look that is new is loaded now (from `install`).
	pub fn set(
		&mut self,
		install: &Path,
		bodies: &[OtherBody],
	) {
		if bodies.is_empty() && self.shown.is_empty() {
			return;
		}
		let models = self.models.get_or_insert_with(|| CharacterModels::at(install.to_owned()));
		let mut kept: HashMap<(usize, BodySex), Made> = HashMap::new();
		let mut shown = Vec::with_capacity(bodies.len());
		for body in bodies {
			let key = (look_address(&body.look), body.sex);
			let made = kept
				.entry(key)
				.or_insert_with(|| self.made.remove(&key).unwrap_or_else(|| make(models, body)));
			shown.push(Shown {
				template: made.template.clone(),
				body: body.clone(),
			});
		}
		self.made = kept;
		self.shown = shown;
	}

	/// Whether the list holds a body.
	pub fn is_empty(&self) -> bool {
		self.shown.is_empty()
	}

	/// The bodies posed and standing where the part of the world `picture` puts them, the farthest first (a body nearer the viewer is drawn later).
	/// With `window_scale_remainder` they stand at the exact place at the window's resolution (the zoomed levels that draw bodies at the window's scale), else on
	/// whole pixels of the zoom-1 picture.
	pub fn over(
		&self,
		picture: &WorldRect,
		window_scale_remainder: Option<(f64, f64)>,
	) -> Vec<PosedBody> {
		let mut posed: Vec<PosedBody> = self
			.shown
			.iter()
			.filter_map(|shown| {
				let template = shown.template.as_ref()?;
				let placement = placement_in(shown, picture, window_scale_remainder);
				is_near_the_part(&placement, picture).then(|| {
					body_with_pose_for_pass(
						template,
						shown.body.place,
						placement,
						shown.body.pose.as_ref(),
					)
				})
			})
			.collect();
		posed.sort_by(|a, b| a.placement.feet_key.total_cmp(&b.placement.feet_key));
		posed
	}
}

/// Puts a body into a list that is ordered farthest first, after the bodies that are as far or farther and before the nearer ones, so that a nearer body is drawn over it.
pub fn insert_by_depth(
	bodies: &mut Vec<PosedBody>,
	body: PosedBody,
) {
	let at = bodies.partition_point(|other| other.placement.feet_key <= body.placement.feet_key);
	bodies.insert(at, body);
}

fn placement_in(
	shown: &Shown,
	picture: &WorldRect,
	window_scale_remainder: Option<(f64, f64)>,
) -> BodyPlacement {
	let body = &shown.body;
	match window_scale_remainder {
		Some(remainder) => {
			placement_of_body_at_window_scale(body.place, picture, body.angle, body.sex, remainder)
		}
		None => placement_of_body(body.place, picture, body.angle, body.sex),
	}
}

fn is_near_the_part(
	placement: &BodyPlacement,
	picture: &WorldRect,
) -> bool {
	let (x, y) = placement.feet_pixel;
	x > -DRAWN_MARGIN
		&& y > -DRAWN_MARGIN
		&& x < picture.width as f32 + DRAWN_MARGIN
		&& y < picture.height as f32 + DRAWN_MARGIN
}

/// The address that tells one look from another; no look is the plain body.
fn look_address(look: &Option<Arc<CharacterLook>>) -> usize {
	look.as_ref().map_or(0, |look| Arc::as_ptr(look) as usize)
}

/// The meshes, skeleton and footprint of a body's look.
fn make(
	models: &mut CharacterModels,
	body: &OtherBody,
) -> Made {
	let loaded = match &body.look {
		Some(look) => models.dressed(body.sex, look),
		None => models.body(body.sex),
	};
	let shadow =
		models.shadow_picture().map(|texture| ground_shadow(texture, FULL_LIGHT, ON_THE_FLOOR));
	Made {
		_look: body.look.clone(),
		template: loaded.map(|loaded| BodyToDraw {
			meshes: loaded.meshes,
			rest: loaded.rest,
			placement: BodyPlacement {
				feet_pixel: (0.0, 0.0),
				feet_key: 0.0,
				angle: 0.0,
				sex: body.sex,
				origin: (0, 0),
			},
			footprint: loaded.footprint,
			own_tile: (0, 0, 0),
			shadow,
		}),
	}
}

#[cfg(test)]
mod tests {
	use pz_render_shared::projection::FollowedPosition;

	use super::*;

	fn install() -> Option<std::path::PathBuf> {
		pz_core::local_config::oracle_install()
			.ok()
			.filter(|path| path.join("media/models_X/Skinned/MaleBody.x").is_file())
	}

	fn body_at(
		x: f64,
		y: f64,
	) -> OtherBody {
		OtherBody {
			place: FollowedPosition {
				x,
				y,
				level: 0.0,
			},
			angle: 0.5,
			sex: BodySex::Male,
			look: None,
			pose: None,
		}
	}

	fn picture() -> WorldRect {
		WorldRect {
			left: 0,
			top: 0,
			width: 1280,
			height: 720,
		}
	}

	/// Each body of the list stands at the pixel the projection draws its feet at, the farther one is first, and a body far outside the part is not drawn.
	#[test]
	fn the_bodies_stand_where_the_projection_puts_them_the_farthest_first_and_far_ones_are_left_out()
	 {
		let Some(install) = install() else {
			return;
		};
		let mut others = OtherBodies::default();
		assert!(others.is_empty());
		// feet_pixel of (x, y) is (64 (x - y), 32 (x + y)) in a picture at the origin
		let list = [body_at(12.0, 10.0), body_at(10.0, 10.0), body_at(400.0, 10.0)];
		others.set(&install, &list);
		assert!(!others.is_empty());
		let posed = others.over(&picture(), None);
		assert_eq!(posed.len(), 2, "the body 390 squares away is left out");
		assert!(posed[0].placement.feet_key < posed[1].placement.feet_key);
		assert_eq!(posed[0].placement.feet_pixel.1, 32.0 * 20.0);
		assert_eq!(posed[1].placement.feet_pixel, (128.0, 32.0 * 22.0));
		assert_eq!(posed[1].placement.angle, 0.5);
		assert_eq!(posed[0].own_tile, (10, 10, 0));
		// at the window's scale the feet stand at the exact place less the picture's remainder
		let scaled = others.over(&picture(), Some((0.25, 0.5)));
		assert_eq!(scaled[1].placement.feet_pixel, (127.75, 32.0 * 22.0 - 0.5));
		// the list is replaced, not added to
		others.set(&install, &[]);
		assert!(others.over(&picture(), None).is_empty());
	}

	/// A body inserted into the list stands after the bodies as far or farther and before the nearer ones.
	#[test]
	fn a_body_is_inserted_by_its_depth_among_the_others() {
		let Some(install) = install() else {
			return;
		};
		let mut others = OtherBodies::default();
		others.set(&install, &[body_at(10.0, 10.0), body_at(10.0, 12.0)]);
		let mut posed = others.over(&picture(), None);
		assert_eq!(posed.len(), 2);
		let mut between = posed[0].clone();
		between.placement.feet_key = 21.0;
		let mut north = posed[0].clone();
		north.placement.feet_key = 5.0;
		let mut south = posed[0].clone();
		south.placement.feet_key = 40.0;
		insert_by_depth(&mut posed, between);
		insert_by_depth(&mut posed, north);
		insert_by_depth(&mut posed, south);
		let keys: Vec<f64> = posed.iter().map(|body| body.placement.feet_key).collect();
		assert_eq!(keys, vec![5.0, 20.0, 21.0, 22.0, 40.0]);
	}

	/// The same plain body listed twice is made once: the meshes of the two are the same shared model.
	#[test]
	fn bodies_with_the_same_look_share_their_meshes() {
		let Some(install) = install() else {
			return;
		};
		let mut others = OtherBodies::default();
		others.set(&install, &[body_at(10.0, 10.0), body_at(11.0, 10.0)]);
		let posed = others.over(&picture(), None);
		assert_eq!(posed.len(), 2);
		assert!(std::sync::Arc::ptr_eq(&posed[0].meshes[0].model, &posed[1].meshes[0].model));
	}
}
