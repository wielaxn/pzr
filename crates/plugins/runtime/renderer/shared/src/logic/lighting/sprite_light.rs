//! The colours a sprite is multiplied by (`spec/render/lighting-draw.md` LD1 to LD4).

use pz_light::{Light, WallSides};

use crate::world::ObjectRole;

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
		_ => LitAs::Object,
	}
}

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
		}
	}

	/// A wall quad's colours: top left, top right, bottom right, bottom left.
	pub const fn wall(corners: [Light; 4]) -> SpriteLight {
		SpriteLight {
			corners,
			shape: LightShape::Rectangle,
			in_vision_shadow: false,
			role: LightRole::Wall,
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

	/// The same light, for a sprite the vision polygon darkens.
	pub const fn darkened_by_vision(self) -> SpriteLight {
		SpriteLight {
			in_vision_shadow: true,
			..self
		}
	}

	/// Whether the sprite is drawn black: every corner has no light.
	pub fn is_black(&self) -> bool {
		self.corners.iter().all(|corner| corner.is_black())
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
		assert_eq!(lit_as(ObjectRole::CornerPost), LitAs::Object);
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
