//! What one square of the world holds as the renderer reads it: its objects in list order with the sprites each shows and the
//! render rules applied to them (stack offsets, passes, roles). Made by [`RenderWorld::square_at`](super::RenderWorld::square_at).

use super::trees::fade::{is_tall, trunk_piece_name};
use pz_world::ObjectKind;

use crate::sprites::MaskPart;

use super::passes::DrawPass;
use super::roles::{Edge, ObjectRole};
use crate::lighting::{LitAs, ObjectTint};

/// One object of a square: the sprite it shows and the sprites attached to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectSprites {
	pub shown: String,
	pub attached: Vec<String>,
	/// A lit lamp's second sprite, drawn over the square (lighting.md Li7).
	pub lamp_overlay: Option<String>,
	/// Height offset in 96ths of a level from standing on a table; the object's sprites are drawn twice this many
	/// pixels higher (objects.md P2).
	pub lift_units: i32,
	/// What the object is when the map made it (`None` for objects erosion made), which decides its pass for windows,
	/// doors and curtains.
	pub kind: Option<ObjectKind>,
	/// The pass that paints the object (objects.md T1).
	pub pass: DrawPass,
	/// What the object is when walls are cut (cutaway.md C9 to C13).
	pub role: ObjectRole,
	/// The object is a tree (its picture's tile has the object type `tree`): its frame is centred on the tile whatever its size, and it
	/// fades near the player (projection.md S2, edges-and-shadows.md E6). A sprite the scene adds as an object of its own is not one.
	pub is_tree: bool,
	/// The object fades to 0.66 when it covers the player's picture (cutaway.md C14): furniture, containers, pieces that block.
	pub near_fade: bool,
	/// Where the object's sprite sits in its sprite grid, as squares from the grid's corner: a piece of several squares (a bed) fades whole
	/// (C14), so its parts find each other by this. `None` for a one-square sprite.
	pub grid_offset: Option<(i32, i32)>,
	/// The door is open (objects.md D4): it shows the open picture.
	pub door_open: bool,
	/// The picture's tile has the object type `WestRoofB`, `WestRoofM` or `WestRoofT`: a roof piece that overhangs and fades beside a
	/// collapsed building (cutout-audit.md CO-L5).
	pub roof_overhang: bool,
	/// The picture's tile has the property `ForceAmbient` (roof pieces): its sprites are drawn with the sky's ambient grey instead of the
	/// light of the square (`lighting-draw.md` LD6).
	pub ambient_lit: bool,
	/// The object's place in its square's list on the map; `None` for an object the renderer made up (a snow tile, an erosion object has one too).
	pub source_index: Option<usize>,
}

impl ObjectSprites {
	/// A flat sprite the world did not place, lying on the floor of its square (a snow tile): no attached sprites, no lift, no fade.
	pub fn plain_floor(name: String) -> ObjectSprites {
		ObjectSprites {
			shown: name,
			attached: Vec::new(),
			lamp_overlay: None,
			lift_units: 0,
			kind: None,
			pass: DrawPass::Ordinary,
			role: ObjectRole::Floor,
			is_tree: false,
			near_fade: false,
			grid_offset: None,
			door_open: false,
			roof_overhang: false,
			ambient_lit: false,
			source_index: None,
		}
	}
}

/// A sprite to draw with the placement and layer of the object it belongs to.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawnSprite {
	pub name: String,
	pub lift_units: i32,
	pub pass: DrawPass,
	/// The object's alpha, 0 to 1 (a cut-away door, window or piece of furniture is drawn with less).
	pub alpha: f32,
	/// See [`ObjectSprites::is_tree`].
	pub is_tree: bool,
	/// The sprite is the bare branches of a tree that has leaves attached: the fade draws no dark outline on it (edges-and-shadows.md E5).
	pub branch_layer: bool,
	/// The sprite is a leaf layer attached to the branches of a tree object: when the crown of a tall tree is cut away the leaves go with it
	/// down to the foot, and only the base sprite keeps its lowest rows (the stock draws a stump there).
	pub leaf_layer: bool,
	/// The sprite is the trunk piece of a tall tree's picture (tree-fade.md TF14): drawn only while the tree is cut.
	pub stump_piece: bool,
	/// See [`ObjectSprites::near_fade`].
	pub near_fade: bool,
	/// See [`ObjectSprites::grid_offset`].
	pub grid_offset: Option<(i32, i32)>,
	/// The sprite is drawn this many pixels right and down of where its frame puts it (an open door, objects.md D9).
	pub shift_pixels: (i32, i32),
	/// Cut down through the mask blocks of cutaway.md C9, by the frame columns each covers (`None`: left whole).
	pub cut: Option<Vec<MaskPart>>,
	/// The sprite belongs to the group the stock draws each frame, 0.44 pixel low and bilinear (edges-and-shadows.md E3a): furniture and
	/// other tiles with the geometry property `Translucent`, windows, curtains, and anything that is fading. Not closed doors.
	pub late_shifted: bool,
	/// How the sprite takes its colour from its square: a floor by the four vertex colours, a wall piece as a quad, anything else by the
	/// square's own colour (`lighting-draw.md` LD1 to LD3).
	pub lit_as: LitAs,
	/// The sprite is drawn in the highlight colour of its object (`spec/render/object-highlight.md` OH3).
	pub tint: Option<ObjectTint>,
}

/// How an object looks on this picture beyond its sprites: its alpha and whether its sprites are cut down.
#[derive(Debug, Clone, PartialEq)]
pub struct ObjectLook {
	pub alpha: f32,
	pub cut: Option<Vec<MaskPart>>,
	/// A second picture of the object's shown sprite, cut down through these masks and drawn over the first at full strength: the outline of a
	/// garage door's doorway round the door drawn whole (`None`: no second picture).
	pub outline: Option<Vec<MaskPart>>,
}

impl ObjectLook {
	/// Not faded, not cut.
	pub fn plain() -> ObjectLook {
		ObjectLook {
			alpha: 1.0,
			cut: None,
			outline: None,
		}
	}
}

/// objects.md T1, O5: the objects of one square keep their list order, so a sprite listed after a late-pass sprite of its square is
/// painted in the late pass too (a wall piece listed after a table covers it, a roof edge listed after a pipe covers the pipe).
pub fn keep_list_order_after_late_sprites(sprites: &mut [DrawnSprite]) {
	let mut after_late = false;
	for sprite in sprites {
		if after_late {
			sprite.pass = DrawPass::Late;
		}
		after_late |= sprite.pass.is_late();
	}
}

/// objects.md D9a: where an open door's picture sits against the place its frame gives it, in pixels right and down: fitted on the open
/// doors of the interior goldens (the three open west doors of `int-g1` agree on 1, 1; the open north door of two scenes on -2, 3).
const OPEN_WEST_DOOR_SHIFT_PIXELS: (i32, i32) = (1, 1);
const OPEN_NORTH_DOOR_SHIFT_PIXELS: (i32, i32) = (0, 0);

fn open_door_shift(object: &ObjectSprites) -> (i32, i32) {
	match object.role {
		ObjectRole::Door(Edge::West) if object.door_open => OPEN_WEST_DOOR_SHIFT_PIXELS,
		ObjectRole::Door(Edge::North) if object.door_open => OPEN_NORTH_DOOR_SHIFT_PIXELS,
		_ => (0, 0),
	}
}

/// edges-and-shadows.md E3a: the objects the stock draws one by one in its late pass, shifted: those painted in the late pass by their
/// tile property, window or curtain kind, and any object that is fading. A closed door is drawn from a model and is not shifted.
fn is_in_the_shifted_group(
	object: &ObjectSprites,
	alpha: f32,
) -> bool {
	let one_by_one =
		object.pass.is_late() || object.pass == DrawPass::FurnitureInSquareOrder;
	let late_by_kind = one_by_one && object.kind != Some(ObjectKind::Door);
	late_by_kind || alpha < 1.0
}

/// A lit lamp's second sprite with the lift of its object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawnOverlay {
	pub name: String,
	pub lift_units: i32,
	/// The host object's pass: the overlay is painted right after the host's sprites.
	pub pass: DrawPass,
}

/// The second picture of a sprite that has an outline: the sprite cut down through the outline's masks, at full strength.
fn outline_sprite(
	shown: &DrawnSprite,
	outline: &[MaskPart],
) -> DrawnSprite {
	DrawnSprite {
		alpha: 1.0,
		pass: DrawPass::Late,
		late_shifted: false,
		cut: Some(outline.to_vec()),
		lit_as: LitAs::Unlit,
		tint: None,
		..shown.clone()
	}
}

/// A garage door drawn whole and faded on a cut square: it is lit with its own square's colour, not as a wall piece with the vertex colours of its edge
/// (a ghost over an unseen interior is black, measured on `r_gar_d_n1_night`).
fn is_a_ghost_garage_door(
	object: &ObjectSprites,
	alpha: f32,
) -> bool {
	alpha < 1.0
		&& matches!(
			object.role,
			ObjectRole::Wall {
				opening: Some(opening),
				..
			} if opening.is_garage_door()
		)
}

/// What one square holds: its objects in list order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SquareContents {
	pub objects: Vec<ObjectSprites>,
}

impl SquareContents {
	/// The sprites in drawing order: each object's shown sprite, then the sprites attached to it. An object whose
	/// picture is empty is in the list but draws nothing (a plant in winter, `spec/data/erosion.md` R36).
	pub fn drawn_sprites(
		&self,
		look_of: &dyn Fn(&ObjectSprites) -> ObjectLook,
		tint_of: &dyn Fn(&ObjectSprites) -> Option<ObjectTint>,
	) -> Vec<DrawnSprite> {
		let mut sprites: Vec<DrawnSprite> = self
			.objects
			.iter()
			.flat_map(|o| {
				let look = look_of(o);
				let tint = tint_of(o);
				let pass = if look.alpha < 1.0 {
					DrawPass::Late
				} else {
					o.pass
				};
				let late_shifted = is_in_the_shifted_group(o, look.alpha);
				let mut drawn: Vec<DrawnSprite> = std::iter::once(&o.shown)
					.chain(&o.attached)
					.enumerate()
					.map(|(index, name)| DrawnSprite {
						name: name.clone(),
						lift_units: o.lift_units,
						pass,
						alpha: look.alpha,
						is_tree: o.is_tree,
						branch_layer: o.is_tree && index == 0 && !o.attached.is_empty(),
						leaf_layer: o.is_tree && index > 0,
						stump_piece: false,
						near_fade: o.near_fade,
						grid_offset: o.grid_offset,
						shift_pixels: open_door_shift(o),
						cut: look.cut.clone(),
						late_shifted,
						lit_as: if o.ambient_lit {
							LitAs::Ambient
						} else if is_a_ghost_garage_door(o, look.alpha) {
							LitAs::Object
						} else {
							crate::lighting::lit_as_named(o.role, name)
						},
						tint: if index == 0 {
							tint
						} else {
							tint.map(ObjectTint::for_attached_sprite)
						},
					})
					.collect();
				if let Some(outline) = &look.outline {
					drawn.push(outline_sprite(&drawn[0], outline));
				}
				if o.is_tree && is_tall(&o.shown) {
					let stumps: Vec<DrawnSprite> = drawn
						.iter()
						.filter_map(|sprite| {
							let name = trunk_piece_name(&sprite.name)?;
							Some(DrawnSprite {
								name,
								stump_piece: true,
								..sprite.clone()
							})
						})
						.collect();
					drawn.extend(stumps);
				}
				drawn
			})
			.filter(|sprite| !sprite.name.is_empty() && sprite.alpha > 0.0)
			.collect();
		keep_list_order_after_late_sprites(&mut sprites);
		sprites
	}

	/// The sprite names in drawing order.
	pub fn sprite_names(&self) -> Vec<String> {
		self.drawn_sprites(&|_| ObjectLook::plain(), &|_| None)
			.into_iter()
			.filter(|s| !s.stump_piece)
			.map(|s| s.name)
			.collect()
	}

	/// The overlay sprites of the square's lit lamps. A lamp that is not drawn (alpha 0, cutaway.md C22) has no glow.
	pub fn lamp_overlays(
		&self,
		look_of: &dyn Fn(&ObjectSprites) -> ObjectLook,
	) -> Vec<DrawnOverlay> {
		self.objects
			.iter()
			.filter(|o| look_of(o).alpha > 0.0)
			.filter_map(|o| {
				Some(DrawnOverlay {
					name: o.lamp_overlay.clone()?,
					lift_units: o.lift_units,
					pass: o.pass,
				})
			})
			.collect()
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::world::roles::Opening;

	fn object(
		shown: &str,
		attached: &[&str],
	) -> ObjectSprites {
		ObjectSprites {
			shown: shown.to_owned(),
			attached: attached.iter().map(|name| (*name).to_owned()).collect(),
			lamp_overlay: None,
			lift_units: 0,
			kind: None,
			pass: DrawPass::Ordinary,
			role: ObjectRole::Other,
			is_tree: false,
			near_fade: false,
			grid_offset: None,
			door_open: false,
			roof_overhang: false,
			ambient_lit: false,
			source_index: None,
		}
	}

	#[test]
	fn a_garage_door_drawn_as_a_ghost_is_lit_by_its_own_square_and_a_whole_one_as_a_wall() {
		let mut door = object("walls_garage_01_4", &[]);
		door.role = ObjectRole::Wall {
			north: true,
			west: false,
			drawn_whole: false,
			opening: Some(Opening::GarageDoorMiddle),
		};
		let square = SquareContents {
			objects: vec![door],
		};
		let lit_as = |alpha: f32| {
			square
				.drawn_sprites(
					&|_| ObjectLook {
						alpha,
						cut: None,
						outline: None,
					},
					&|_| None,
				)
				.remove(0)
				.lit_as
		};
		assert_eq!(lit_as(0.4), LitAs::Object, "the ghost takes its square's colour");
		assert!(matches!(lit_as(1.0), LitAs::Wall(_)), "a whole door is a wall piece");
	}

	#[test]
	fn an_object_with_an_empty_picture_stays_in_the_list_but_draws_nothing() {
		let square = SquareContents {
			objects: vec![
				object("blends_natural_01_1", &[]),
				object("", &[]),
				object("f_bushes_1_4", &["f_bushes_1_68"]),
			],
		};
		assert_eq!(square.sprite_names(), ["blends_natural_01_1", "f_bushes_1_4", "f_bushes_1_68"]);
		assert_eq!(square.objects.len(), 3);
	}
}
