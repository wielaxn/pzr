//! The sprites a square draws when no cut-away rule touches it, kept from picture to picture.
//!
//! A square's list of sprites is made of its objects and the rules that fade or cut them. Almost every square of a window has no cut flag
//! near it, is in no collapsed building and so draws its plain list, which depends on the world alone: that list is made once per revision
//! of the square's chunk and shared by every picture. A picture recomputes only the squares the rules touch (`frame::gather`).

use std::sync::Arc;
use std::sync::Mutex;

use pz_world::{ChunkPos, Level};

use super::contents::{DrawnOverlay, DrawnSprite};
use crate::fast_hash::FastMap;
use crate::sprites::SpriteImage;

/// The edge of a chunk in squares.
const CHUNK_SIDE: usize = 8;
const SQUARES_PER_CHUNK_LEVEL: usize = CHUNK_SIDE * CHUNK_SIDE;

/// What a list depends on besides the world: the rules of the picture that change what a square holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListRules {
	/// Furniture and other translucent tiles are ordinary objects (they change the passes of the sprites).
	pub translucent_objects_are_ordinary: bool,
	/// Closed west-edge doors are drawn from their skin (they change a door sprite's name).
	pub west_doors_from_skin: bool,
	/// Gates and fence doors are drawn from their model (they change a gate sprite's name).
	pub gates_from_model: bool,
}

/// The sprites of one square in drawing order with their images, and the second sprites of its lit lamps.
#[derive(Debug, Default)]
pub struct SquareSprites {
	pub sprites: Vec<DrawnSprite>,
	/// The image of each sprite, `None` for a sprite with no picture in the packs.
	pub images: Vec<Option<Arc<SpriteImage>>>,
	pub overlays: Vec<DrawnOverlay>,
	pub overlay_images: Vec<Option<Arc<SpriteImage>>>,
	/// Some object is a roof piece that a collapsed building may fade: a roof piece that overhangs (tile type `WestRoofB`, `M` or `T`) or a
	/// gutter or eave of the roof-edge sheets.
	pub has_roof_overhang: bool,
	/// Some object is an open door, whose look depends on what the player sees: the list is never kept.
	pub has_open_door: bool,
}

/// What a chunk keeps for one square.
#[derive(Debug, Clone)]
pub enum NeutralSlot {
	/// The world has no square there.
	NoSquare,
	/// The list the square draws when no rule touches it.
	Plain(Arc<SquareSprites>),
	/// The square draws something that depends on the player whatever the rules say (an open door): its list is made for every picture.
	AlwaysMade,
}

/// The plain lists of the squares of one level of one chunk, valid for one revision of the chunk and one setting of the list rules.
pub struct NeutralChunk {
	revision: u32,
	rules: ListRules,
	squares: Vec<NeutralSlot>,
}

impl NeutralChunk {
	/// The lists of a chunk's squares, row by row.
	pub fn new(
		revision: u32,
		rules: ListRules,
		squares: Vec<NeutralSlot>,
	) -> NeutralChunk {
		debug_assert_eq!(squares.len(), SQUARES_PER_CHUNK_LEVEL);
		NeutralChunk {
			revision,
			rules,
			squares,
		}
	}

	/// What is kept for the square at (x, y) inside the chunk (0 up to the chunk's edge).
	pub fn square(
		&self,
		x: i32,
		y: i32,
	) -> &NeutralSlot {
		&self.squares[y as usize * CHUNK_SIDE + x as usize]
	}
}

/// The plain lists of the chunks seen so far, by chunk and level.
#[derive(Default)]
pub struct NeutralLists {
	chunks: Mutex<FastMap<(ChunkPos, Level), Arc<NeutralChunk>>>,
}

impl NeutralLists {
	/// The kept lists of a chunk level, when they were made for this revision and these rules.
	pub fn kept(
		&self,
		chunk: ChunkPos,
		level: Level,
		revision: u32,
		rules: ListRules,
	) -> Option<Arc<NeutralChunk>> {
		let chunks = self.chunks.lock().expect("one picture at a time");
		let kept = chunks.get(&(chunk, level))?;
		(kept.revision == revision && kept.rules == rules).then(|| kept.clone())
	}

	/// Keeps the lists of a chunk level, replacing older ones.
	pub fn keep(
		&self,
		chunk: ChunkPos,
		level: Level,
		lists: Arc<NeutralChunk>,
	) {
		self.chunks.lock().expect("one picture at a time").insert((chunk, level), lists);
	}
}
