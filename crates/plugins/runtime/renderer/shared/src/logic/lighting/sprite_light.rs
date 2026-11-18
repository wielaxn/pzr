//! The colours a sprite is multiplied by (`spec/render/lighting-draw.md` LD1 to LD4).

use pz_light::{Light, WallLight, WallSides};

use super::object_tint::ObjectTint;
use crate::world::{Edge, ObjectRole};

/// How a sprite takes its colour from its square.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LitAs {
	/// The ground and what lies flat on it: the four floor vertex colours as a gradient over the tile (LD1).
	Floor,
	/// A wall piece: a quad with the colours of its two vertices on the ground and two above them (LD2).
	Wall(WallSides),
	/// Everything else, and whatever is drawn at full strength: one colour, the square's (LD3).
	Object,
	/// A sprite whose tile forces the ambient (roof pieces): one grey, the sky's ambient, whatever its square holds (LD6).
	Ambient,
	/// A picture drawn at full strength whatever the light of its square (the outline of a garage door's doorway).
	Unlit,
}

/// What an object of the cut-away rules is lit as.
pub fn lit_as(role: ObjectRole) -> LitAs {
	match role {
		ObjectRole::Floor => LitAs::Floor,
		ObjectRole::Wall {
			north,
			west,
			..
		} => LitAs::Wall(WallSides {
			north,
			west,
		}),
		ObjectRole::CornerPost => lit_on_edge(Edge::West),
		_ => LitAs::Object,
	}
}

/// A door, a window and the corner post are lit as the wall on their edge (the post as a west wall), with the vertex colours of the square.
fn lit_on_edge(edge: Edge) -> LitAs {
	LitAs::Wall(WallSides {
		north: edge == Edge::North,
		west: edge == Edge::West,
	})
}

/// What a sprite of an object of `role` is lit as, `name` being the sprite's tile: as [`lit_as`], except that a door frame (the tiles of the door
/// frame sheet) is lit as the wall on its edge, with the colours of the square's vertices, where the door leaf is lit with the square's colour
/// (measured on `r_indoor`, `r_co_night_a1` and `r_light_dark`: the leaf of an open door is black beside a lit frame).
pub fn lit_as_named(
	role: ObjectRole,
	name: &str,
) -> LitAs {
	match role {
		ObjectRole::Door(edge) if name.starts_with(DOOR_FRAME_SHEET_PREFIX) => lit_on_edge(edge),
		ObjectRole::Door(_) => LitAs::Object,
		_ => lit_as(role),
	}
}

/// The sheet of the door frame tiles.
const DOOR_FRAME_SHEET_PREFIX: &str = "fixtures_doors_frames_";

/// The kind of surface a sprite is, for the pictures that tell them apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightRole {
	Floor,
	Wall,
	Object,
}

/// Where the four colours of a [`SpriteLight`] lie.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LightShape {
	/// At the corners of the sprite's rectangle: top left, top right, bottom right, bottom left.
	Rectangle,
	/// At the corners of the diamond of a floor tile: top (the square's north-west corner), right (north-east), bottom (south-east), left
	/// (south-west). The diamond is 128 by 64 pixels and its bounding box starts at `top_left` in the world picture's pixels, whatever part of
	/// the tile the sprite's own trimmed picture covers.
	Diamond {
		top_left: (f32, f32),
	},
	/// A corner wall piece: the four colours are those of its left and right ends (top left, top right, bottom right, bottom left); the two
	/// halves of the picture meet in the middle, where the colours are `apex_top` and `apex_bottom`.
	SplitRectangle {
		apex_top: Light,
		apex_bottom: Light,
	},
}

/// The colours a sprite is multiplied by: four corner colours the picture shades between.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpriteLight {
	pub corners: [Light; 4],
	pub shape: LightShape,
	/// The sprite is darkened by the vision polygon where it lies in the shadow (`vision-darkening.md` VD7): a floor on the player's level.
	pub in_vision_shadow: bool,
	/// Which kind of surface the sprite is; tells a picture of the light (`--classes` of the harness) the floors from the walls and the objects.
	pub role: LightRole,
	/// The sprite belongs to a highlighted object: it is drawn in the highlight colour in place of this light (`spec/render/object-highlight.md` OH3).
	pub tint: Option<ObjectTint>,
}

impl SpriteLight {
	/// Drawn as it is: a picture at full strength (a lamp's glow, a character's picture).
	pub const FULL: SpriteLight = SpriteLight::uniform(Light::FULL);

	/// One colour all over.
	pub const fn uniform(light: Light) -> SpriteLight {
		SpriteLight {
			corners: [light; 4],
			shape: LightShape::Rectangle,
			in_vision_shadow: false,
			role: LightRole::Object,
			tint: None,
		}
	}

	/// A floor tile lit by the four vertex colours of its square; `top_left` is where the tile's diamond starts in the picture.
	// pzr:dev D155 a floor tile's four colours are spread over its diamond as two triangles cut from the left corner to the right one (measured against the stock) and a wall's over its picture's rectangle (not measured)
	pub const fn floor(
		vertices: [Light; 4],
		top_left: (f32, f32),
	) -> SpriteLight {
		SpriteLight {
			corners: vertices,
			shape: LightShape::Diamond {
				top_left,
			},
			in_vision_shadow: false,
			role: LightRole::Floor,
			tint: None,
		}
	}

	/// A wall quad's colours: top left, top right, bottom right, bottom left.
	pub const fn wall(corners: [Light; 4]) -> SpriteLight {
		SpriteLight {
			corners,
			shape: LightShape::Rectangle,
			in_vision_shadow: false,
			role: LightRole::Wall,
			tint: None,
		}
	}

	/// The light of a wall piece as the light rules make it.
	pub const fn of_wall(light: WallLight) -> SpriteLight {
		match light {
			WallLight::Quad(corners) => SpriteLight::wall(corners),
			WallLight::Corner(piece) => SpriteLight {
				corners: [piece.left_top, piece.right_top, piece.right_bottom, piece.left_bottom],
				shape: LightShape::SplitRectangle {
					apex_top: piece.apex_top,
					apex_bottom: piece.apex_bottom,
				},
				in_vision_shadow: false,
				role: LightRole::Wall,
				tint: None,
			},
		}
	}

	/// The same light for a sprite of another kind (a surface drawn at full strength is still a floor or a wall).
	pub const fn of_role(
		self,
		role: LightRole,
	) -> SpriteLight {
		SpriteLight {
			role,
			..self
		}
	}

	/// The same light for a sprite of a highlighted object: the sprite is drawn tinted in place of it.
	pub const fn tinted(
		self,
		tint: ObjectTint,
	) -> SpriteLight {
		SpriteLight {
			tint: Some(tint),
			..self
		}
	}

	/// The same light, for a sprite the vision polygon darkens.
	pub const fn darkened_by_vision(self) -> SpriteLight {
		SpriteLight {
			in_vision_shadow: true,
			..self
		}
	}

	/// Whether the sprite is drawn black: every corner has no light.
	pub fn is_black(&self) -> bool {
		let apex_is_black = match self.shape {
			LightShape::SplitRectangle {
				apex_top,
				apex_bottom,
			} => apex_top.is_black() && apex_bottom.is_black(),
			_ => true,
		};
		apex_is_black && self.corners.iter().all(|corner| corner.is_black())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_floor_is_lit_as_a_floor_a_wall_piece_as_a_wall_and_the_rest_as_objects() {
		assert_eq!(lit_as(ObjectRole::Floor), LitAs::Floor);
		let wall = ObjectRole::Wall {
			north: true,
			west: false,
			drawn_whole: false,
			opening: None,
		};
		assert_eq!(
			lit_as(wall),
			LitAs::Wall(WallSides {
				north: true,
				west: false
			})
		);
		assert_eq!(lit_as(ObjectRole::Other), LitAs::Object);
		let west_wall = LitAs::Wall(WallSides {
			north: false,
			west: true,
		});
		assert_eq!(lit_as(ObjectRole::CornerPost), west_wall);
		assert_eq!(
			lit_as_named(ObjectRole::Door(Edge::West), "fixtures_doors_frames_01_0"),
			west_wall
		);
		assert_eq!(
			lit_as_named(ObjectRole::Door(Edge::West), "fixtures_doors_01_1"),
			LitAs::Object,
			"the leaf of a door is lit with the square's colour"
		);
		assert_eq!(lit_as(ObjectRole::Window(Edge::North)), LitAs::Object);
	}

	#[test]
	fn full_light_is_not_black_and_black_is() {
		assert!(!SpriteLight::FULL.is_black());
		assert!(SpriteLight::uniform(Light::BLACK).is_black());
		assert!(
			!SpriteLight::floor(
				[Light::BLACK, Light::BLACK, Light::grey(1), Light::BLACK],
				(0.0, 0.0)
			)
			.is_black()
		);
	}
}
