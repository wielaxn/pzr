//! What a square is, worked out once from its objects: the facts sight, walls and the cut-away rules ask for.
//!
//! The bits are pure functions of the square's object list and the tile catalog. Each is derived by one rule of the specs
//! named next to it; the set grows by adding bits (`docs/design/world.md` section 2.2).
//!
//! One combining rule: the facts of all the square's objects are joined first, and the square's flags are worked out from the joined
//! facts (`spec/render/vision.md` V31, V32, V33; `spec/render/cutaway.md` C26). An edge of the square blocks sight when the joined
//! facts hold the edge's collide fact and neither its transparent fact nor its door fact; the joined transparent fact is first dropped
//! when some object is a cut piece of that edge that is not transparent itself (a wall piece), so a window or a low wall that shares
//! the square with a full wall piece does not open the edge. The cut-away terms are joined the same way: the wall piece and the wall-like
//! property may come from two different objects. The order of the objects never matters.

use crate::objects::ObjectKind;

use crate::tiles::{EdgeFacts, SpriteFacts};

/// The yes/no facts of one square.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SquareFlags(u32);

impl SquareFlags {
	pub const NONE: SquareFlags = SquareFlags(0);
	/// vision.md V1, V31: the north (west) edge of the square blocks sight.
	pub const NORTH_WALL: SquareFlags = SquareFlags(1 << 0);
	pub const WEST_WALL: SquareFlags = SquareFlags(1 << 1);
	/// cutaway.md C26: the square has a north (west) cut piece (not the corner post) and one of the wall-like properties.
	pub const NORTH_WALL_LIKE: SquareFlags = SquareFlags(1 << 2);
	pub const WEST_WALL_LIKE: SquareFlags = SquareFlags(1 << 3);
	/// cutaway.md Terms: the south-east corner post, which never counts as a wall run.
	pub const CORNER_POST: SquareFlags = SquareFlags(1 << 4);
	/// vision.md V1: an object that is solid, one that blocks sight, and any object marked `trans`.
	pub const SOLID: SquareFlags = SquareFlags(1 << 5);
	pub const BLOCKS_SIGHT: SquareFlags = SquareFlags(1 << 6);
	pub const TRANS: SquareFlags = SquareFlags(1 << 7);
	/// vision.md V1, map-extras.md B8: a floor object, and a floor that can be seen through.
	pub const SOLID_FLOOR: SquareFlags = SquareFlags(1 << 8);
	pub const TRANSPARENT_FLOOR: SquareFlags = SquareFlags(1 << 9);
	/// vision.md V2: special objects of those kinds (their state is read through `WorldView::object_state`).
	pub const HAS_DOOR: SquareFlags = SquareFlags(1 << 10);
	pub const HAS_WINDOW: SquareFlags = SquareFlags(1 << 11);
	pub const HAS_CURTAIN: SquareFlags = SquareFlags(1 << 12);

	/// Combines the facts of a square's objects: the sprite facts of each object and the kind of each object.
	pub fn of_objects(objects: impl IntoIterator<Item = (SpriteFacts, ObjectKind)>) -> SquareFlags {
		let mut facts = SpriteFacts::NONE;
		let mut flags = SquareFlags::NONE;
		for (object_facts, kind) in objects {
			facts = facts.with(object_facts);
			flags = flags.with(kind_flag(kind));
		}
		flags.with(from_facts(facts))
	}

	/// The flag word, for hashing and for tests that compare two storages.
	pub fn bits(self) -> u32 {
		self.0
	}

	pub fn has(
		self,
		other: SquareFlags,
	) -> bool {
		self.0 & other.0 == other.0
	}

	/// All the flags of both.
	pub fn with(
		self,
		other: SquareFlags,
	) -> SquareFlags {
		SquareFlags(self.0 | other.0)
	}

	fn if_true(
		self,
		condition: bool,
	) -> SquareFlags {
		if condition {
			self
		} else {
			SquareFlags::NONE
		}
	}
}

fn kind_flag(kind: ObjectKind) -> SquareFlags {
	match kind {
		ObjectKind::Door => SquareFlags::HAS_DOOR,
		ObjectKind::Window => SquareFlags::HAS_WINDOW,
		ObjectKind::Curtain => SquareFlags::HAS_CURTAIN,
		_ => SquareFlags::NONE,
	}
}

/// The flags that follow from the combined sprite facts of a square.
fn from_facts(facts: SpriteFacts) -> SquareFlags {
	let direct = |fact: SpriteFacts, flag: SquareFlags| flag.if_true(facts.has(fact));
	let north = edge_flags(
		facts,
		SpriteFacts::NORTH_EDGE,
		SquareFlags::NORTH_WALL,
		SquareFlags::NORTH_WALL_LIKE,
	);
	let west = edge_flags(
		facts,
		SpriteFacts::WEST_EDGE,
		SquareFlags::WEST_WALL,
		SquareFlags::WEST_WALL_LIKE,
	);
	north
		.with(west)
		.with(direct(SpriteFacts::CORNER_POST, SquareFlags::CORNER_POST))
		.with(direct(SpriteFacts::SOLID, SquareFlags::SOLID))
		.with(direct(SpriteFacts::BLOCKS_SIGHT, SquareFlags::BLOCKS_SIGHT))
		.with(direct(SpriteFacts::TRANS, SquareFlags::TRANS))
		.with(direct(SpriteFacts::SOLID_FLOOR, SquareFlags::SOLID_FLOOR))
		.with(direct(SpriteFacts::TRANSPARENT_FLOOR, SquareFlags::TRANSPARENT_FLOOR))
}

/// The block bit and the wall-like bit of one edge of a square (vision.md V31, cutaway.md C26).
fn edge_flags(
	facts: SpriteFacts,
	edge: EdgeFacts,
	blocks: SquareFlags,
	wall_like: SquareFlags,
) -> SquareFlags {
	let see_through = facts.has(edge.transparent) && !facts.has(edge.opaque_cut_piece);
	let blocks_sight = facts.has(edge.collides) && !see_through && !facts.has(edge.door);
	let is_wall_like =
		facts.has(edge.garage_leaf) || (facts.has(edge.cut_piece) && facts.has(edge.wall_like));
	blocks.if_true(blocks_sight).with(wall_like.if_true(is_wall_like))
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_data_tiles::Sprite;

	fn facts_of(
		flags: &[&str],
		properties: &[&str],
	) -> SpriteFacts {
		let mut sprite = Sprite::for_tile("test_tile_0", 1);
		for flag in flags {
			sprite.set_flag(flag);
		}
		for property in properties {
			sprite.properties.insert((*property).to_owned(), String::new());
		}
		SpriteFacts::of_sprite(&sprite)
	}

	fn flags_of(objects: &[(&[&str], &[&str], ObjectKind)]) -> SquareFlags {
		SquareFlags::of_objects(
			objects.iter().map(|(flags, properties, kind)| (facts_of(flags, properties), *kind)),
		)
	}

	#[test]
	fn a_floor_alone_is_a_solid_floor_and_nothing_else() {
		let flags = flags_of(&[(&["solidfloor"], &[], ObjectKind::Plain)]);
		assert_eq!(flags, SquareFlags::SOLID_FLOOR);
	}

	#[test]
	fn v1_a_wall_on_the_north_edge_blocks_it_a_door_piece_and_a_see_through_one_do_not() {
		let wall = flags_of(&[(&["collideN", "cutN"], &["WallN"], ObjectKind::Plain)]);
		assert!(wall.has(SquareFlags::NORTH_WALL) && !wall.has(SquareFlags::WEST_WALL));
		let door = flags_of(&[(&["collideN", "doorN", "cutN"], &["DoorWallN"], ObjectKind::Door)]);
		assert!(!door.has(SquareFlags::NORTH_WALL) && door.has(SquareFlags::HAS_DOOR));
		let glass = flags_of(&[(
			&["collideN", "transparentN", "cutN"],
			&["WallNTrans"],
			ObjectKind::Plain,
		)]);
		assert!(!glass.has(SquareFlags::NORTH_WALL));
	}

	#[test]
	fn v1_solid_blocks_sight_and_trans_are_separate_bits() {
		let flags =
			flags_of(&[(&["solid"], &[], ObjectKind::Plain), (&["trans"], &[], ObjectKind::Plain)]);
		assert!(flags.has(SquareFlags::SOLID) && flags.has(SquareFlags::TRANS));
		assert!(!flags.has(SquareFlags::BLOCKS_SIGHT));
		assert!(
			flags_of(&[(&["blocksight"], &[], ObjectKind::Plain)]).has(SquareFlags::BLOCKS_SIGHT)
		);
	}

	#[test]
	fn cutaway_terms_a_cut_piece_with_a_wall_like_property_makes_the_square_wall_like() {
		let wall = flags_of(&[(&["collideW", "cutW"], &["WallW"], ObjectKind::Plain)]);
		assert!(wall.has(SquareFlags::WEST_WALL_LIKE) && !wall.has(SquareFlags::NORTH_WALL_LIKE));
		// A piece with the cut flag but no wall-like property is not wall-like.
		let glass = flags_of(&[(&["transparentW", "cutW"], &["WallWTrans"], ObjectKind::Plain)]);
		assert!(!glass.has(SquareFlags::WEST_WALL_LIKE));
	}

	// spec: cutaway.md Terms (a wall-like square holds a garage door), C8 d (measured: the open leaves of a door row are cut with the row)
	#[test]
	fn a_square_holding_a_garage_door_leaf_is_wall_like_on_its_edge_open_or_shut() {
		let open_north = flags_of(&[(&["doorN", "open"], &["GarageDoor"], ObjectKind::Door)]);
		assert!(
			open_north.has(SquareFlags::NORTH_WALL_LIKE)
				&& !open_north.has(SquareFlags::WEST_WALL_LIKE)
		);
		let open_west = flags_of(&[(&["doorW", "open"], &["GarageDoor"], ObjectKind::Door)]);
		assert!(
			open_west.has(SquareFlags::WEST_WALL_LIKE)
				&& !open_west.has(SquareFlags::NORTH_WALL_LIKE)
		);
		let plain_open_door = flags_of(&[(&["doorN", "open"], &[], ObjectKind::Door)]);
		assert!(!plain_open_door.has(SquareFlags::NORTH_WALL_LIKE));
		assert!(!open_north.has(SquareFlags::NORTH_WALL), "an open leaf blocks no sight");
	}

	#[test]
	fn c26_the_cut_flag_and_the_wall_like_property_may_come_from_two_objects_but_a_window_alone_is_not_enough()
	 {
		let window = (&[][..], &["WindowN"][..], ObjectKind::Window);
		let glass_piece = (&["transparentN", "cutN"][..], &["WallNTrans"][..], ObjectKind::Plain);
		let door_frame =
			(&["collideN", "doorN", "cutN"][..], &["DoorWallNTrans"][..], ObjectKind::Plain);
		assert!(flags_of(&[window, glass_piece]).has(SquareFlags::NORTH_WALL_LIKE));
		assert!(flags_of(&[glass_piece, window]).has(SquareFlags::NORTH_WALL_LIKE));
		assert!(flags_of(&[window, door_frame]).has(SquareFlags::NORTH_WALL_LIKE));
		let alone = flags_of(&[window]);
		assert!(!alone.has(SquareFlags::NORTH_WALL_LIKE) && alone.has(SquareFlags::HAS_WINDOW));
		// A collide-only tile (no cut flag) beside a window is not wall-like either.
		let railing = (&["collideN"][..], &[][..], ObjectKind::Plain);
		assert!(!flags_of(&[railing, window]).has(SquareFlags::NORTH_WALL_LIKE));
	}

	#[test]
	fn cutaway_terms_the_corner_post_is_its_own_bit_and_curtains_are_noted() {
		let post = flags_of(&[(&["WallSE", "cutW"], &[], ObjectKind::Plain)]);
		assert!(post.has(SquareFlags::CORNER_POST));
		assert!(!post.has(SquareFlags::WEST_WALL_LIKE));
		let curtain = flags_of(&[(&[], &[], ObjectKind::Curtain)]);
		assert_eq!(curtain, SquareFlags::HAS_CURTAIN);
	}

	#[test]
	fn v31_a_wall_piece_takes_the_transparency_of_its_square_away_a_door_flag_stays() {
		let wall = (&["collideN", "cutN"][..], &["WallN"][..], ObjectKind::Plain);
		let window = (&["transparentN"][..], &["WindowN"][..], ObjectKind::Window);
		let door = (&["doorN"][..], &[][..], ObjectKind::Door);
		assert!(flags_of(&[wall, window]).has(SquareFlags::NORTH_WALL));
		assert!(flags_of(&[window, wall]).has(SquareFlags::NORTH_WALL));
		assert!(!flags_of(&[wall, door]).has(SquareFlags::NORTH_WALL));
		assert!(!flags_of(&[door, wall]).has(SquareFlags::NORTH_WALL));
	}

	#[test]
	fn v31_a_railing_and_a_see_through_tile_pass_but_a_bare_cut_piece_of_the_same_edge_closes_them()
	{
		let railing = (&["collideN"][..], &[][..], ObjectKind::Plain);
		let glass = (&["transparentN", "cutN"][..], &[][..], ObjectKind::Plain);
		let bare_north_cut = (&["cutN"][..], &[][..], ObjectKind::Plain);
		let bare_west_cut = (&["cutW"][..], &[][..], ObjectKind::Plain);
		assert!(!flags_of(&[railing, glass]).has(SquareFlags::NORTH_WALL));
		assert!(flags_of(&[railing, glass, bare_north_cut]).has(SquareFlags::NORTH_WALL));
		assert!(!flags_of(&[railing, glass, bare_west_cut]).has(SquareFlags::NORTH_WALL));
	}
}
