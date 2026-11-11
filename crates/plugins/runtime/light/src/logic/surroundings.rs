//! What the light rules read of the world: which squares exist, which are open to the sky, which the player has seen, how light crosses the
//! edge between two squares, and what light the sources give a square.
//!
//! The renderer implements this over the world's squares and the vision plugin's flags; a test implements it over a few arrays.

use super::light::Light;

/// How light crosses the edge between two squares that touch along a side (`spec/render/lighting-grid.md` LG7, `lighting.md` Li19).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeLight {
	/// A wall, a shut door or anything else that stops sight stops light.
	Stopped,
	/// Light passes where sight passes: an open door, an open or smashed window, a doorway, plain ground. Each step costs 16 bytes.
	Passes,
	/// A shut curtain lets a third of the light through and costs no step.
	ThroughShutCurtain,
}

impl EdgeLight {
	/// Whether any light crosses.
	pub fn lets_light_through(self) -> bool {
		self != EdgeLight::Stopped
	}
}

/// The world as the light rules read it, square by square. Squares are named by their x and y on the one level the rules work on.
pub trait LightSurroundings {
	/// Whether the world has a square there. An absent square holds no light and is left out of every rule.
	fn has_square(
		&self,
		x: i32,
		y: i32,
	) -> bool;

	/// Whether the square is open to the sky: outdoors, with nothing roofing it over.
	fn is_open_to_sky(
		&self,
		x: i32,
		y: i32,
	) -> bool;

	/// Whether the player has seen the square (`spec/render/vision-darkening.md` VD1). An unseen square gets no ground light of its own (VD2).
	fn is_seen(
		&self,
		x: i32,
		y: i32,
	) -> bool;

	/// How light crosses the edge between two squares that touch along a side. The answer is the same from either side.
	fn edge_between(
		&self,
		from: (i32, i32),
		to: (i32, i32),
	) -> EdgeLight;

	/// The light the lit rooms give the square: their colour on every square of the room and its fall-off outside (`lighting-sources.md` LT5). It
	/// joins the ground light, so it reads as the ground does at the edge of what the player has seen (`lighting.md` Li17).
	fn light_of_rooms(
		&self,
		_x: i32,
		_y: i32,
	) -> Light {
		Light::BLACK
	}

	/// The light the sources (lamps, fires, rooms, held lights) give the square; black where none reaches it. The ground light and the
	/// sources do not add: each channel of the square takes the larger (`lighting.md` Li9). The sources are `lighting-sources.md`.
	fn light_of_sources(
		&self,
		_x: i32,
		_y: i32,
	) -> Light {
		Light::BLACK
	}
}
