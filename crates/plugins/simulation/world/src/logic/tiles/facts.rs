//! What one tile says about the squares it is on: a small set of yes/no facts read from its definition once.
//!
//! The facts of the objects of a square are combined (any object having the fact is enough) into the square's
//! [`SquareFlags`](crate::terrain::SquareFlags); the edge rules of the square need the tile's flags themselves, not a verdict per tile
//! (spec `spec/render/vision.md` V31). The property and flag names are the ones the tile definition files
//! spell (spec `spec/render/cutaway.md` Terms, `spec/render/vision.md` V1).

use pz_data_tiles::Sprite;

/// A wall-like square also holds one of these (cutaway.md Terms).
const NORTH_WALL_LIKE_PROPERTIES: [&str; 4] = ["WallN", "WallNW", "DoorWallN", "WindowN"];
const WEST_WALL_LIKE_PROPERTIES: [&str; 4] = ["WallW", "WallNW", "DoorWallW", "WindowW"];

/// The tile flags that decide an edge (vision.md V1, V31), and the facts that record them.
const NORTH_EDGE_FLAGS: EdgeFlags = EdgeFlags {
	collide: "collideN",
	transparent: "transparentN",
	door: "doorN",
	cut: "cutN",
};
const WEST_EDGE_FLAGS: EdgeFlags = EdgeFlags {
	collide: "collideW",
	transparent: "transparentW",
	door: "doorW",
	cut: "cutW",
};
/// The tile property of a leaf of a garage door; the open picture of a leaf has no wall property and no cut flag, only this one and the edge's door flag.
const GARAGE_DOOR_PROPERTY: &str = "GarageDoor";
const CORNER_POST_FLAG: &str = "WallSE";
const SOLID_FLAG: &str = "solid";
const BLOCKS_SIGHT_FLAG: &str = "blocksight";
const TRANS_FLAG: &str = "trans";
const SOLID_FLOOR_FLAG: &str = "solidfloor";
const TRANSPARENT_FLOOR_FLAG: &str = "transparentFloor";

struct EdgeFlags {
	collide: &'static str,
	transparent: &'static str,
	door: &'static str,
	cut: &'static str,
}

/// The facts that describe one edge of a tile (north or west).
#[derive(Debug, Clone, Copy)]
pub struct EdgeFacts {
	/// The tile has the collide, transparent and door flag of the edge (vision.md V1).
	pub collides: SpriteFacts,
	pub transparent: SpriteFacts,
	pub door: SpriteFacts,
	/// The tile has the cut flag of the edge and is not the corner post: a wall piece (cutaway.md C26, vision.md V33).
	pub cut_piece: SpriteFacts,
	/// A cut piece that is not itself transparent on that edge: it takes the transparent flag away from its square (vision.md V31).
	pub opaque_cut_piece: SpriteFacts,
	/// Has one of the properties that make a square wall-like on that edge (cutaway.md Terms).
	pub wall_like: SpriteFacts,
	/// Is a leaf of a garage door on that edge, open or shut: a square that holds one is wall-like by itself (cutaway.md Terms).
	pub garage_leaf: SpriteFacts,
}

/// The facts of one tile, as a set of bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SpriteFacts(u32);

impl SpriteFacts {
	pub const NORTH_EDGE: EdgeFacts = EdgeFacts {
		collides: SpriteFacts(1 << 0),
		transparent: SpriteFacts(1 << 1),
		door: SpriteFacts(1 << 2),
		cut_piece: SpriteFacts(1 << 3),
		opaque_cut_piece: SpriteFacts(1 << 4),
		wall_like: SpriteFacts(1 << 5),
		garage_leaf: SpriteFacts(1 << 18),
	};
	pub const WEST_EDGE: EdgeFacts = EdgeFacts {
		collides: SpriteFacts(1 << 6),
		transparent: SpriteFacts(1 << 7),
		door: SpriteFacts(1 << 8),
		cut_piece: SpriteFacts(1 << 9),
		opaque_cut_piece: SpriteFacts(1 << 10),
		wall_like: SpriteFacts(1 << 11),
		garage_leaf: SpriteFacts(1 << 19),
	};
	pub const CORNER_POST: SpriteFacts = SpriteFacts(1 << 12);
	pub const SOLID: SpriteFacts = SpriteFacts(1 << 13);
	pub const BLOCKS_SIGHT: SpriteFacts = SpriteFacts(1 << 14);
	pub const TRANS: SpriteFacts = SpriteFacts(1 << 15);
	pub const SOLID_FLOOR: SpriteFacts = SpriteFacts(1 << 16);
	pub const TRANSPARENT_FLOOR: SpriteFacts = SpriteFacts(1 << 17);

	pub const NONE: SpriteFacts = SpriteFacts(0);

	/// Reads the facts out of a tile definition.
	pub fn of_sprite(sprite: &Sprite) -> SpriteFacts {
		let is_corner_post = sprite.has_flag(CORNER_POST_FLAG);
		let edge = |flags: &EdgeFlags, facts: EdgeFacts, wall_like: &[&str]| {
			let is_cut_piece = sprite.has_flag(flags.cut) && !is_corner_post;
			let is_transparent = sprite.has_flag(flags.transparent);
			let is_wall_like = wall_like.iter().any(|key| sprite.property(key).is_some());
			let is_garage_leaf =
				sprite.property(GARAGE_DOOR_PROPERTY).is_some() && sprite.has_flag(flags.door);
			SpriteFacts::NONE
				.with(facts.collides.if_true(sprite.has_flag(flags.collide)))
				.with(facts.transparent.if_true(is_transparent))
				.with(facts.door.if_true(sprite.has_flag(flags.door)))
				.with(facts.cut_piece.if_true(is_cut_piece))
				.with(facts.opaque_cut_piece.if_true(is_cut_piece && !is_transparent))
				.with(facts.wall_like.if_true(is_wall_like))
				.with(facts.garage_leaf.if_true(is_garage_leaf))
		};
		SpriteFacts::NONE
			.with(edge(&NORTH_EDGE_FLAGS, SpriteFacts::NORTH_EDGE, &NORTH_WALL_LIKE_PROPERTIES))
			.with(edge(&WEST_EDGE_FLAGS, SpriteFacts::WEST_EDGE, &WEST_WALL_LIKE_PROPERTIES))
			.with(SpriteFacts::CORNER_POST.if_true(is_corner_post))
			.with(SpriteFacts::SOLID.if_true(sprite.has_flag(SOLID_FLAG)))
			.with(SpriteFacts::BLOCKS_SIGHT.if_true(sprite.has_flag(BLOCKS_SIGHT_FLAG)))
			.with(SpriteFacts::TRANS.if_true(sprite.has_flag(TRANS_FLAG)))
			.with(SpriteFacts::SOLID_FLOOR.if_true(sprite.has_flag(SOLID_FLOOR_FLAG)))
			.with(SpriteFacts::TRANSPARENT_FLOOR.if_true(sprite.has_flag(TRANSPARENT_FLOOR_FLAG)))
	}

	/// The facts of all of them together.
	pub fn with(
		self,
		other: SpriteFacts,
	) -> SpriteFacts {
		SpriteFacts(self.0 | other.0)
	}

	/// Whether every fact of `other` is here.
	pub fn has(
		self,
		other: SpriteFacts,
	) -> bool {
		self.0 & other.0 == other.0
	}

	fn if_true(
		self,
		condition: bool,
	) -> SpriteFacts {
		if condition {
			self
		} else {
			SpriteFacts::NONE
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn tile(
		flags: &[&str],
		properties: &[&str],
	) -> Sprite {
		let mut sprite = Sprite::for_tile("test_tile_0", 1);
		for flag in flags {
			sprite.set_flag(flag);
		}
		for property in properties {
			sprite.properties.insert((*property).to_owned(), String::new());
		}
		sprite
	}

	#[test]
	fn a_plain_wall_is_a_colliding_cut_piece_and_wall_like_on_its_own_edge_only() {
		let wall = SpriteFacts::of_sprite(&tile(&["collideN", "cutN"], &["WallN"]));
		let (north, west) = (SpriteFacts::NORTH_EDGE, SpriteFacts::WEST_EDGE);
		assert!(wall.has(north.collides) && wall.has(north.wall_like));
		assert!(wall.has(north.cut_piece) && wall.has(north.opaque_cut_piece));
		assert!(!wall.has(west.collides) && !wall.has(west.cut_piece));
	}

	#[test]
	fn a_see_through_cut_piece_is_a_cut_piece_but_does_not_take_transparency_away() {
		let west = SpriteFacts::WEST_EDGE;
		let glass =
			SpriteFacts::of_sprite(&tile(&["collideW", "transparentW", "cutW"], &["WallWTrans"]));
		assert!(glass.has(west.transparent) && glass.has(west.cut_piece));
		assert!(!glass.has(west.opaque_cut_piece) && !glass.has(west.wall_like));
		let door = SpriteFacts::of_sprite(&tile(&["collideN", "doorN", "cutN"], &["DoorWallN"]));
		let north = SpriteFacts::NORTH_EDGE;
		assert!(door.has(north.door) && door.has(north.opaque_cut_piece));
	}

	#[test]
	fn the_corner_post_is_not_a_cut_piece() {
		let west = SpriteFacts::WEST_EDGE;
		let post = SpriteFacts::of_sprite(&tile(&["WallSE", "cutW"], &[]));
		assert!(post.has(SpriteFacts::CORNER_POST));
		assert!(!post.has(west.cut_piece) && !post.has(west.opaque_cut_piece));
	}

	// spec: cutaway.md Terms (a wall-like square holds a garage door), C8 d (measured: the open leaves of a door row are cut with the row)
	#[test]
	fn a_leaf_of_a_garage_door_is_a_garage_leaf_on_its_edge_whether_it_is_open_or_shut() {
		let (north, west) = (SpriteFacts::NORTH_EDGE, SpriteFacts::WEST_EDGE);
		let open_north = SpriteFacts::of_sprite(&tile(&["doorN", "open"], &["GarageDoor"]));
		assert!(open_north.has(north.garage_leaf) && !open_north.has(west.garage_leaf));
		assert!(!open_north.has(north.cut_piece), "the open leaf is not a wall piece");
		let shut_west =
			SpriteFacts::of_sprite(&tile(&["doorW", "collideW", "cutW"], &["GarageDoor", "WallW"]));
		assert!(shut_west.has(west.garage_leaf) && !shut_west.has(north.garage_leaf));
		let plain_open_door = SpriteFacts::of_sprite(&tile(&["doorN", "open"], &[]));
		assert!(
			!plain_open_door.has(north.garage_leaf),
			"an open door of the other kinds is no garage leaf"
		);
	}

	#[test]
	fn a_window_property_alone_is_wall_like_but_not_a_cut_piece() {
		let west = SpriteFacts::WEST_EDGE;
		let window = SpriteFacts::of_sprite(&tile(&[], &["WindowW"]));
		assert!(window.has(west.wall_like) && !window.has(west.cut_piece));
		assert_eq!(SpriteFacts::of_sprite(&tile(&[], &[])), SpriteFacts::NONE);
	}
}
