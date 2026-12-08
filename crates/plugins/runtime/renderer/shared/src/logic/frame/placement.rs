//! The sprites of a picture as placed on the world picture, and whether two pictures hold the same ones in a window.
//!
//! A cached world picture (the client's canvas) may stand in for the picture of another camera when every sprite that
//! reaches that camera's window is the same sprite, in the same place, with the same light, fade, cut and pass, in the same
//! order. That is what [`PictureMap::same_in_window`] asks.

use std::sync::Arc;

use super::TreeLook;
use super::build::tie_bias_class;
use super::{Frame, FrameStats};
use crate::fast_hash::FastMap;
use crate::lighting::{LightShape, SpriteLight};
use crate::rules::RenderRules;
use crate::sprites::SpriteImage;
use crate::stopwatch::Lap;
use crate::world::DrawPass;

/// One sprite of a picture, in whole pixels of the world picture.
#[derive(Debug, Clone)]
pub struct Placement {
	pub image: Arc<SpriteImage>,
	pub tile: (i32, i32, i32),
	pub left: i64,
	pub top: i64,
	pub width: i64,
	pub height: i64,
	pub pass: DrawPass,
	pub alpha: f32,
	pub light: SpriteLight,
	pub lamp_glow: bool,
	pub late_shifted: bool,
	/// The first sprite of its tile that is drawn in the ordinary pass (the same-tile order rule reads it).
	pub first_in_tile: bool,
	/// The tree fade the sprite is drawn with (E6): it moves with the player, so a cached picture is stale when it changes.
	pub tree: Option<TreeLook>,
	/// Levels added to the sprite's depth (the placeholder character stands between whole keys); zero for the sprites of the world.
	pub depth_shift_levels: f32,
	/// The signature of a 3D body's footprint (zero for the sprites of the world): equal signatures draw the same body.
	pub model_signature: u64,
}

impl Placement {
	/// Whether the two placements are the same sprite in the same place with the same pass, alpha, light and shift.
	pub fn is_identical_to(
		&self,
		other: &Placement,
	) -> bool {
		self.image.name == other.image.name
			&& self.tile == other.tile
			&& (self.left, self.top, self.width, self.height)
				== (other.left, other.top, other.width, other.height)
			&& self.pass == other.pass
			&& self.alpha == other.alpha
			&& self.light == other.light
			&& self.lamp_glow == other.lamp_glow
			&& self.late_shifted == other.late_shifted
			&& self.first_in_tile == other.first_in_tile
			&& self.tree == other.tree
			&& self.depth_shift_levels == other.depth_shift_levels
			&& self.model_signature == other.model_signature
	}
}

type TileKey = (i32, i32, i32);

/// How many sprites of the same name the tile has before this one in the list, counting this one in `seen`.
fn seen_before<'a>(
	seen: &mut FastMap<(TileKey, &'a str), u32>,
	placement: &'a Placement,
) -> u32 {
	let count = seen.entry((placement.tile, placement.image.name.as_str())).or_insert(0);
	*count += 1;
	*count - 1
}

impl Placement {
	/// Where the sprite lies in the world, for a picture whose top-left corner is at `area`'s.
	fn in_world(
		&self,
		area: &WorldRect,
	) -> WorldRect {
		WorldRect {
			left: self.left + area.left,
			top: self.top + area.top,
			width: self.width,
			height: self.height,
		}
	}
}

/// A rectangle of the world, in the camera's offset units (zoom-1 pixels): the place of a picture or of a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldRect {
	pub left: i64,
	pub top: i64,
	pub width: i64,
	pub height: i64,
}

impl WorldRect {
	pub fn right(&self) -> i64 {
		self.left + self.width
	}

	pub fn bottom(&self) -> i64 {
		self.top + self.height
	}

	/// Whether `other` lies inside this rectangle.
	pub fn contains(
		&self,
		other: &WorldRect,
	) -> bool {
		other.left >= self.left
			&& other.top >= self.top
			&& other.right() <= self.right()
			&& other.bottom() <= self.bottom()
	}

	/// The smallest rectangle that holds both.
	pub fn union(
		&self,
		other: &WorldRect,
	) -> WorldRect {
		let (left, top) = (self.left.min(other.left), self.top.min(other.top));
		WorldRect {
			left,
			top,
			width: self.right().max(other.right()) - left,
			height: self.bottom().max(other.bottom()) - top,
		}
	}

	/// Whether the two rectangles share a pixel.
	pub fn meets(
		&self,
		other: &WorldRect,
	) -> bool {
		self.left < other.right()
			&& self.right() > other.left
			&& self.top < other.bottom()
			&& self.bottom() > other.top
	}
}

/// What a picture's depths are counted from: the smallest tile depth key and the northmost tile row of its sprites. Every depth of the
/// picture is relative to them (the tie biases of the roof-edge sheets grow with the row distance from the northmost row), so a picture
/// drawn with other references can differ from the exact one in ties.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DepthReferences {
	pub smallest_key: i32,
	pub northmost_row: i32,
}

/// The sprites of one picture and where the picture lies in the world.
#[derive(Debug, Clone)]
pub struct PictureMap {
	pub area: WorldRect,
	pub references: DepthReferences,
	pub placements: Vec<Placement>,
	/// How long each step of making the map took (empty for a map made by hand); not part of what the map says.
	pub phases: Vec<Lap>,
}

impl PictureMap {
	/// The placements that reach `window`, in drawing order, as places in the world.
	fn in_window<'a>(
		&'a self,
		window: &'a WorldRect,
	) -> impl Iterator<Item = &'a Placement> {
		self.placements.iter().filter(move |p| {
			let at = WorldRect {
				left: p.left + self.area.left,
				top: p.top + self.area.top,
				width: p.width,
				height: p.height,
			};
			at.meets(window)
		})
	}

	/// Whether this picture and `other` hold the same sprites in the same places, in the same order, among those that reach `window`, and
	/// the ties between them (decided by the tie biases of [`tie_bias_class`]) would go the same way under each picture's own references.
	pub fn same_in_window(
		&self,
		other: &PictureMap,
		window: &WorldRect,
		rules: &RenderRules,
	) -> bool {
		self.first_difference(other, window, rules).is_none()
	}

	/// The smallest rectangle of the world that holds every sprite that differs between this picture and `newer`: a sprite only in one of
	/// them, or in both with another place, pass, alpha, light or shift, counted where it was and where it is now. `None` when they are
	/// identical. Pixels outside the rectangle are drawn from sprites that are the same in both, in the same order.
	pub fn changed_region(
		&self,
		newer: &PictureMap,
	) -> Option<WorldRect> {
		// Identical pictures have no difference to bound.
		self.first_difference_anywhere(newer)?;
		let mut kept: FastMap<(TileKey, &str, u32), &Placement> = FastMap::default();
		let mut seen: FastMap<(TileKey, &str), u32> = FastMap::default();
		for placement in &self.placements {
			let nth = seen_before(&mut seen, placement);
			kept.insert((placement.tile, placement.image.name.as_str(), nth), placement);
		}
		let mut region: Option<WorldRect> = None;
		let mut grow = |placement: &Placement, area: &WorldRect| {
			let at = placement.in_world(area);
			region = Some(region.map_or(at, |so_far| so_far.union(&at)));
		};
		seen.clear();
		for placement in &newer.placements {
			let nth = seen_before(&mut seen, placement);
			match kept.remove(&(placement.tile, placement.image.name.as_str(), nth)) {
				Some(old) if old.is_identical_to(placement) => {}
				Some(old) => {
					grow(old, &self.area);
					grow(placement, &newer.area);
				}
				None => grow(placement, &newer.area),
			}
		}
		for old in kept.values() {
			grow(old, &self.area);
		}
		region
	}

	/// What differs first between the two maps taken whole, in words: the area, the depth references, and every sprite with everything
	/// that is known of it, in order. `None` when they are identical; the check of the kept squares and lists against a map made from
	/// scratch.
	pub fn first_difference_anywhere(
		&self,
		other: &PictureMap,
	) -> Option<String> {
		if (self.area, self.references) != (other.area, other.references) {
			return Some("another area or depth references".to_owned());
		}
		if self.placements.len() != other.placements.len() {
			return Some(format!(
				"{} sprites against {}",
				self.placements.len(),
				other.placements.len()
			));
		}
		self.placements
			.iter()
			.zip(&other.placements)
			.enumerate()
			.find(|(_, (a, b))| !a.is_identical_to(b))
			.map(|(index, (a, b))| {
				format!(
					"sprite {index}: {} at {:?} against {} at {:?}",
					a.image.name, a.tile, b.image.name, b.tile
				)
			})
	}

	/// What differs first between the two pictures in `window`, in words; `None` when [`PictureMap::same_in_window`].
	pub fn first_difference(
		&self,
		other: &PictureMap,
		window: &WorldRect,
		rules: &RenderRules,
	) -> Option<String> {
		let mut mine = self.in_window(window);
		let mut theirs = other.in_window(window);
		loop {
			match (mine.next(), theirs.next()) {
				(None, None) => return None,
				(Some(a), Some(b)) => {
					if let Some(what) = self.difference_of_sprites(a, other, b, rules) {
						return Some(format!(
							"{} at {:?} against {} at {:?}: {what}",
							a.image.name, a.tile, b.image.name, b.tile
						));
					}
				}
				(Some(a), None) => {
					return Some(format!("{} is only in this picture", a.image.name));
				}
				(None, Some(b)) => return Some(format!("{} is only in the other", b.image.name)),
			}
		}
	}

	fn difference_of_sprites(
		&self,
		a: &Placement,
		other: &PictureMap,
		b: &Placement,
		rules: &RenderRules,
	) -> Option<&'static str> {
		let checks = [
			("another sprite", a.image.name == b.image.name),
			("another tile", a.tile == b.tile),
			(
				"another place",
				a.left + self.area.left == b.left + other.area.left
					&& a.top + self.area.top == b.top + other.area.top
					&& (a.width, a.height) == (b.width, b.height),
			),
			("another pass", a.pass == b.pass),
			("another alpha", a.alpha == b.alpha),
			("another light", same_light(&a.light, &self.area, &b.light, &other.area)),
			("another lamp glow", a.lamp_glow == b.lamp_glow),
			("another late shift", a.late_shifted == b.late_shifted),
			("another first of its tile", a.first_in_tile == b.first_in_tile),
			("another tree fade", same_tree_fade(a, &self.area, b, &other.area)),
			("another depth shift", a.depth_shift_levels == b.depth_shift_levels),
			("another body signature", a.model_signature == b.model_signature),
			(
				"another tie bias class",
				tie_bias_class(a, self.references, rules)
					== tie_bias_class(b, other.references, rules),
			),
		];
		checks.into_iter().find(|(_, same)| !same).map(|(what, _)| what)
	}
}

/// Whether two sprites are lit the same: the colours, the kind, whether the polygon darkens them, and the place a floor's diamond starts at, read in the
/// world (each picture's area added; the diamond's corner is counted in the pixels of its own picture).
fn same_light(
	a: &SpriteLight,
	a_area: &WorldRect,
	b: &SpriteLight,
	b_area: &WorldRect,
) -> bool {
	let in_world = |light: &SpriteLight, area: &WorldRect| match light.shape {
		LightShape::Diamond {
			top_left,
		} => SpriteLight {
			shape: LightShape::Diamond {
				top_left: (top_left.0 + area.left as f32, top_left.1 + area.top as f32),
			},
			..*light
		},
		_ => *light,
	};
	in_world(a, a_area) == in_world(b, b_area)
}

/// Whether two placements carry the same tree fade, the places in it read in the world (each picture's area added).
fn same_tree_fade(
	a: &Placement,
	a_area: &WorldRect,
	b: &Placement,
	b_area: &WorldRect,
) -> bool {
	let (left_a, top_a) = (a_area.left as f32, a_area.top as f32);
	let (left_b, top_b) = (b_area.left as f32, b_area.top as f32);
	match (a.tree, b.tree) {
		(None, None) => true,
		(Some(x), Some(y)) => {
			(x.fade, x.crown, x.zone, x.outline, x.piece, x.dissolve)
				== (y.fade, y.crown, y.zone, y.outline, y.piece, y.dissolve)
				&& x.zone_centre.0 + left_a == y.zone_centre.0 + left_b
				&& x.zone_centre.1 + top_a == y.zone_centre.1 + top_b
		}
		_ => false,
	}
}

/// A frame with the map of its sprites.
#[derive(Debug, Clone)]
pub struct MappedFrame {
	pub frame: Frame,
	pub stats: FrameStats,
	pub map: PictureMap,
}

#[cfg(test)]
mod tests {
	use super::*;

	fn sprite(name: &str) -> Arc<SpriteImage> {
		Arc::new(SpriteImage {
			name: name.to_owned(),
			width: 10,
			height: 10,
			offset: (0, 0),
			frame: (128, 256),
			rgba: Vec::new(),
			depth: None,
			drawn_at_zero: Vec::new(),
		})
	}

	fn placement(
		name: &str,
		left: i64,
		top: i64,
	) -> Placement {
		Placement {
			image: sprite(name),
			tile: (1, 1, 0),
			left,
			top,
			width: 10,
			height: 10,
			pass: DrawPass::Ordinary,
			alpha: 1.0,
			light: SpriteLight::FULL,
			lamp_glow: false,
			late_shifted: false,
			first_in_tile: false,
			tree: None,
			depth_shift_levels: 0.0,
			model_signature: 0,
		}
	}

	fn map(
		origin: (i64, i64),
		placements: Vec<Placement>,
	) -> PictureMap {
		PictureMap {
			area: WorldRect {
				left: origin.0,
				top: origin.1,
				width: 100,
				height: 100,
			},
			references: DepthReferences {
				smallest_key: 0,
				northmost_row: 0,
			},
			placements,
			phases: Vec::new(),
		}
	}

	fn window() -> WorldRect {
		WorldRect {
			left: 1000,
			top: 1000,
			width: 50,
			height: 50,
		}
	}

	#[test]
	fn the_same_sprite_in_the_same_place_of_the_world_matches_whatever_the_picture_origin() {
		let a = map((990, 990), vec![placement("a", 20, 20)]);
		let b = map((1000, 1000), vec![placement("a", 10, 10)]);
		assert!(a.same_in_window(&b, &window(), &RenderRules::FAITHFUL));
	}

	#[test]
	fn a_sprite_outside_the_window_does_not_matter() {
		let a = map((0, 0), vec![placement("a", 1020, 1020), placement("far", 5, 5)]);
		let b = map((0, 0), vec![placement("a", 1020, 1020)]);
		assert!(a.same_in_window(&b, &window(), &RenderRules::FAITHFUL));
	}

	#[test]
	fn another_light_a_missing_sprite_or_another_order_is_a_difference() {
		let a = map((0, 0), vec![placement("a", 1020, 1020), placement("b", 1030, 1030)]);
		let mut dark = a.clone();
		dark.placements[0].light = SpriteLight::uniform(pz_light::Light::BLACK);
		assert!(!a.same_in_window(&dark, &window(), &RenderRules::FAITHFUL));
		let mut fewer = a.clone();
		fewer.placements.pop();
		assert!(!a.same_in_window(&fewer, &window(), &RenderRules::FAITHFUL));
		let mut swapped = a.clone();
		swapped.placements.swap(0, 1);
		assert!(!a.same_in_window(&swapped, &window(), &RenderRules::FAITHFUL));
	}

	#[test]
	fn identical_pictures_have_no_changed_region() {
		let a = map((0, 0), vec![placement("a", 10, 10), placement("b", 40, 40)]);
		assert_eq!(a.changed_region(&a.clone()), None);
	}

	#[test]
	fn a_sprite_that_changes_adds_its_old_and_its_new_place_and_nothing_else_does() {
		let before = map(
			(0, 0),
			vec![placement("a", 10, 10), placement("b", 40, 40), placement("c", 90, 90)],
		);
		let mut after = before.clone();
		after.placements[1].left = 60;
		after.placements[1].alpha = 0.5;
		let region = before.changed_region(&after).expect("something changed");
		assert_eq!(
			region,
			WorldRect {
				left: 40,
				top: 40,
				width: 30,
				height: 10
			}
		);
	}

	#[test]
	fn a_sprite_that_appears_or_goes_is_a_change_where_it_is_and_the_sprites_round_it_are_not() {
		let before = map((100, 100), vec![placement("a", 10, 10), placement("c", 90, 90)]);
		let mut after = before.clone();
		after.placements.insert(1, placement("b", 40, 50));
		let appeared = before.changed_region(&after).expect("b appeared");
		assert_eq!(
			appeared,
			WorldRect {
				left: 140,
				top: 150,
				width: 10,
				height: 10
			}
		);
		let gone = after.changed_region(&before).expect("b went");
		assert_eq!(gone, appeared);
	}

	#[test]
	fn two_sprites_of_one_name_on_a_tile_are_told_apart_by_their_order() {
		let before = map((0, 0), vec![placement("a", 10, 10), placement("a", 50, 50)]);
		let mut after = before.clone();
		after.placements[1].left = 55;
		let region = before.changed_region(&after).expect("the second a moved");
		assert_eq!((region.left, region.top, region.right()), (50, 50, 65));
	}
}
