//! What the tree fade needs while a picture's sprites are placed: the character, the rooms round him, the clock of the frame and the
//! numbers of the trees (spec tree-fade.md TF2 to TF15). One [`TreeEnv`] serves one picture; the numbers it reads and writes outlast it.

use super::fade::{
	COVERING_TARGET, Character, FadeSpeeds, Piece, RoomBox, RoomFacts, TreeClock, TreeFadeStates,
	TreeKey, TreeLook, TreeValues, is_cut, is_flagged, is_tall, look_of,
};
use crate::world::DrawnSprite;
use crate::world::cutaway::{RoomKey, SquareMap};

/// The tree object being placed: its base sprite is followed by its attached leaf sprites, which share these.
#[derive(Debug, Clone, Copy)]
struct Object {
	values: TreeValues,
	flagged: bool,
	cut: bool,
}

/// TF2, Q271, Q299: the stock draws a tree when both of two things hold (`tf_trace_cull2.lua`: 763 trees, no mismatch). (1) The 8 by 8 chunk of
/// squares that holds the tree meets the window: its screen rectangle, from its left corner to its right corner and from its top corner to its
/// bottom corner, is not past the window's edges (the bottom 960 units lower than the window's). (2) The tree's square corner is not outside the window
/// enlarged by 384 units to the sides, 64 above and 960 below (picture units, the window's middle being where the character's feet are 56 up).
/// The first is why where trees stop to the side moves with where the player stands in the chunk grid.
const MARGIN_SIDES: f32 = 384.0;
const MARGIN_ABOVE: f32 = 64.0;
const MARGIN_BELOW: f32 = 960.0;
/// The square's corner place is half a square's height above the place of its middle, which is where the sprite's foot is.
const CORNER_ABOVE_FOOT: f32 = 32.0;
const CHUNK_SQUARES: i32 = 8;
const HALF_TILE_ACROSS: f32 = 64.0;
const HALF_TILE_DOWN: f32 = 32.0;

/// TF2, Q271: whether a tree on `square` whose square's foot lies `from_middle` units from the window's middle is drawn, the window being
/// `window_half` units half its size.
pub fn is_drawn_in_window(
	square: (i32, i32),
	from_middle: (f32, f32),
	window_half: (f32, f32),
) -> bool {
	let corner_down = from_middle.1 - CORNER_ABOVE_FOOT;
	from_middle.0.abs() < window_half.0 + MARGIN_SIDES
		&& -window_half.1 - MARGIN_ABOVE < corner_down
		&& corner_down < window_half.1 + MARGIN_BELOW
		&& chunk_meets_window(square, (from_middle.0, corner_down), window_half)
}

/// Whether the chunk of `square` meets the window; `corner` is the square's corner place from the window's middle.
fn chunk_meets_window(
	(x, y): (i32, i32),
	corner: (f32, f32),
	window_half: (f32, f32),
) -> bool {
	let to_chunk_x = (x.div_euclid(CHUNK_SQUARES) * CHUNK_SQUARES - x) as f32;
	let to_chunk_y = (y.div_euclid(CHUNK_SQUARES) * CHUNK_SQUARES - y) as f32;
	let side = CHUNK_SQUARES as f32;
	let left = corner.0 + HALF_TILE_ACROSS * (to_chunk_x - (to_chunk_y + side));
	let right = corner.0 + HALF_TILE_ACROSS * ((to_chunk_x + side) - to_chunk_y);
	let top = corner.1 + HALF_TILE_DOWN * (to_chunk_x + to_chunk_y);
	let bottom = corner.1 + HALF_TILE_DOWN * (to_chunk_x + to_chunk_y + 2.0 * side);
	right > -window_half.0
		&& left < window_half.0
		&& bottom > -window_half.1
		&& top < window_half.1 + MARGIN_BELOW
}

/// What a sprite's place in a tree object's list comes to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TreeSprite {
	/// Not a tree object, or no one to fade it for.
	Plain,
	/// The tree is not drawn at all (its square is outside the window by more than the margins).
	NotDrawn,
	/// A tree object: its look, `None` when it is drawn whole.
	Tree(Option<TreeLook>),
}

/// The rules and the window of one picture, which the tree fade needs besides the character and the clock.
#[derive(Debug, Clone, Copy)]
pub struct TreeOptions {
	/// Q215: the bare branches get the outline too.
	pub outline_on_branches: bool,
	/// Q265: a tall tree can be cut.
	pub crown_cut: bool,
	/// Q297: the ramp of the fade is a dissolve of single pixels.
	pub dissolve: bool,
	/// Q298: a tree drawn for the first time starts with crown value 0 and fades in (TF11). Off: it comes whole.
	pub new_trees_fade_in: bool,
	/// Q300: the lengths of the fade going out and coming in, in seconds; `None` is the stock's 0.045 per unit of the frame multiplier.
	pub fade_seconds: Option<(f32, f32)>,
	/// Q299: a tree is left undrawn when the middle of its square is outside the window by more than the margins, though its picture may reach
	/// into the window. Off: a tree is drawn whenever any of its picture is in the window.
	pub cull_by_foot: bool,
	/// The window's middle on this picture, in its units.
	pub zone_centre: (f32, f32),
	/// Half the window's size in units of the picture.
	pub window_half: (f32, f32),
}

/// The inputs of the tree fade for one picture.
pub struct TreeEnv<'a> {
	/// The camera character, or `None` for a free camera: no tree fades for nobody.
	pub character: Option<Character>,
	pub rooms: RoomFacts,
	/// The frame's clock and whether the character is in a vehicle; `None`: the settled picture (the harness).
	pub clock: Option<(TreeClock, bool)>,
	pub states: &'a mut TreeFadeStates,
	/// Q215: the bare branches get the outline too.
	pub outline_on_branches: bool,
	/// Q265: a tall tree can be cut.
	pub crown_cut: bool,
	/// The ramp of the fade is a dissolve of single pixels, not one alpha over the whole picture (Q297).
	pub dissolve: bool,
	/// Q299: see [`TreeOptions::cull_by_foot`].
	pub cull_by_foot: bool,
	/// The window's middle on this picture, in its units: where the see-through picture is centred.
	pub zone_centre: (f32, f32),
	/// Half the window's size in units of the picture: a tree is drawn only when its square's place is inside the window enlarged by the
	/// margins of TF2.
	pub window_half: (f32, f32),
	last_square: Option<(i32, i32, i32)>,
	ordinal: u8,
	current: Option<Object>,
}

impl<'a> TreeEnv<'a> {
	pub fn new(
		character: Option<Character>,
		rooms: RoomFacts,
		clock: Option<(TreeClock, bool)>,
		states: &'a mut TreeFadeStates,
		options: TreeOptions,
	) -> TreeEnv<'a> {
		let TreeOptions {
			outline_on_branches,
			crown_cut,
			dissolve,
			cull_by_foot,
			new_trees_fade_in,
			fade_seconds,
			zone_centre,
			window_half,
		} = options;
		states.set_first_values(new_trees_fade_in);
		states.set_speeds(
			fade_seconds
				.map_or(FadeSpeeds::STOCK, |(out, back_in)| FadeSpeeds::in_seconds(out, back_in)),
		);
		TreeEnv {
			character,
			rooms,
			clock,
			states,
			outline_on_branches,
			crown_cut,
			dissolve,
			cull_by_foot,
			zone_centre,
			window_half,
			last_square: None,
			ordinal: 0,
			current: None,
		}
	}

	/// The look of one sprite of a square's list, in the list's order: whether it is no tree, a tree not drawn, or a tree object with its look.
	/// `foot` is the middle of the sprite's square on the world picture.
	pub fn look_of_sprite(
		&mut self,
		sprite: &DrawnSprite,
		square: (i32, i32, i32),
		foot: (f32, f32),
	) -> TreeSprite {
		if !sprite.is_tree {
			return TreeSprite::Plain;
		}
		let Some(character) = self.character else {
			return TreeSprite::Plain;
		};
		if !self.is_drawn((square.0, square.1), foot) {
			self.current = None;
			return TreeSprite::NotDrawn;
		}
		if !sprite.leaf_layer && !sprite.stump_piece {
			self.begin_object(sprite, square, &character);
		}
		let Some(object) = self.current else {
			return TreeSprite::Plain;
		};
		let cut_now = object.cut;
		if sprite.stump_piece && !cut_now {
			return TreeSprite::NotDrawn;
		}
		let piece = match (cut_now, sprite.stump_piece) {
			(false, _) => Piece::Whole,
			(true, false) => Piece::Crown,
			(true, true) => Piece::Trunk,
		};
		let outline_allowed = !sprite.branch_layer || self.outline_on_branches;
		TreeSprite::Tree(
			look_of(object.values, object.flagged, piece, outline_allowed, self.zone_centre).map(
				|look| TreeLook {
					dissolve: self.dissolve,
					..look
				},
			),
		)
	}

	/// TF2: whether the tree is drawn, by the place of the middle of its square on the picture.
	fn is_drawn(
		&self,
		square: (i32, i32),
		foot: (f32, f32),
	) -> bool {
		!self.cull_by_foot
			|| is_drawn_in_window(
				square,
				(foot.0 - self.zone_centre.0, foot.1 - self.zone_centre.1),
				self.window_half,
			)
	}

	fn begin_object(
		&mut self,
		sprite: &DrawnSprite,
		square: (i32, i32, i32),
		character: &Character,
	) {
		self.ordinal = if self.last_square == Some(square) {
			self.ordinal.saturating_add(1)
		} else {
			0
		};
		self.last_square = Some(square);
		let key: TreeKey = (square.0, square.1, square.2, self.ordinal);
		let flagged = is_flagged(square, character);
		let tall = is_tall(&sprite.name);
		let cut = tall && self.crown_cut && is_cut(square, character, &self.rooms);
		let on_the_square = tall
			&& (character.x.floor() as i32, character.y.floor() as i32) == (square.0, square.1);
		let target = if on_the_square {
			COVERING_TARGET
		} else {
			1.0
		};
		let values = self.states.values_of(key, (flagged, cut), target, self.clock);
		self.current = Some(Object {
			values,
			flagged,
			cut,
		});
	}
}

/// How far from the character the squares of his own room are looked for, to find the room's bounding box.
const OWN_ROOM_SCAN_SQUARES: i32 = 40;

/// TF13: the rooms of the map round the character: whether any lies within 20 squares, and the bounding box of his own.
pub fn room_facts(
	character: &Character,
	map: &SquareMap,
) -> RoomFacts {
	let (floor_x, floor_y) = (character.x.floor() as i32, character.y.floor() as i32);
	let level = character.level;
	let has_room = |x: i32, y: i32| map.room_of(x, y, level).is_some();
	let own = map
		.room_of(floor_x, floor_y, level)
		.map(|key| own_room_box(map, key, (floor_x, floor_y, level)));
	RoomFacts::read(character, has_room, own)
}

fn own_room_box(
	map: &SquareMap,
	key: RoomKey,
	(floor_x, floor_y, level): (i32, i32, i32),
) -> RoomBox {
	let (mut left, mut top, mut right, mut bottom) = (floor_x, floor_y, floor_x, floor_y);
	for x in floor_x - OWN_ROOM_SCAN_SQUARES..=floor_x + OWN_ROOM_SCAN_SQUARES {
		for y in floor_y - OWN_ROOM_SCAN_SQUARES..=floor_y + OWN_ROOM_SCAN_SQUARES {
			if map.room_of(x, y, level) == Some(key) {
				(left, top, right, bottom) = (left.min(x), top.min(y), right.max(x), bottom.max(y));
			}
		}
	}
	(left, top, right - left + 1, bottom - top + 1)
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::lighting::LitAs;
	use crate::world::DrawPass;

	fn sprite(
		name: &str,
		leaf: bool,
		stump: bool,
	) -> DrawnSprite {
		DrawnSprite {
			name: name.to_owned(),
			lift_units: 0,
			pass: DrawPass::Ordinary,
			alpha: 1.0,
			is_tree: true,
			branch_layer: !leaf,
			leaf_layer: leaf,
			stump_piece: stump,
			near_fade: false,
			grid_offset: None,
			shift_pixels: (0, 0),
			cut: None,
			late_shifted: false,
			lit_as: LitAs::Object,
			tint: None,
		}
	}

	fn env<'a>(
		states: &'a mut TreeFadeStates,
		crown_cut: bool,
	) -> TreeEnv<'a> {
		let character = Character {
			x: 100.5,
			y: 100.5,
			level: 0,
			aiming: false,
			in_vehicle: false,
		};
		let rooms = RoomFacts {
			own_room: None,
			room_near: true,
		};
		TreeEnv::new(
			Some(character),
			rooms,
			None,
			states,
			TreeOptions {
				outline_on_branches: false,
				crown_cut,
				dissolve: false,
				cull_by_foot: true,
				new_trees_fade_in: true,
				fade_seconds: None,
				zone_centre: (640.0, 360.0),
				window_half: (640.0, 360.0),
			},
		)
	}

	/// The three sprites of a tall tree object on a square 4 east of the character: base, leaves, stump piece of the base.
	fn looks(crown_cut: bool) -> Vec<TreeSprite> {
		let mut states = TreeFadeStates::default();
		let mut trees = env(&mut states, crown_cut);
		let foot = (640.0, 360.0);
		let square = (104, 100, 0);
		vec![
			trees.look_of_sprite(&sprite("e_redmapleJUMBOXXL_1_0", false, false), square, foot),
			trees.look_of_sprite(&sprite("e_redmapleJUMBOXXL_1_4", true, false), square, foot),
			trees.look_of_sprite(&sprite("e_redmapleJUMBOXXL_1_12", false, true), square, foot),
		]
	}

	#[test]
	fn with_the_crown_cut_on_a_tall_tree_near_a_building_draws_its_pictures_as_crown_and_its_stump_as_trunk()
	 {
		let drawn = looks(true);
		let piece = |sprite: &TreeSprite| match sprite {
			TreeSprite::Tree(Some(look)) => look.piece,
			other => panic!("no look: {other:?}"),
		};
		assert_eq!(piece(&drawn[0]), Piece::Crown);
		assert_eq!(piece(&drawn[1]), Piece::Crown);
		assert_eq!(piece(&drawn[2]), Piece::Trunk);
	}

	#[test]
	fn with_the_crown_cut_off_a_tall_tree_only_fades_and_its_stump_is_not_drawn() {
		let drawn = looks(false);
		for sprite in &drawn[..2] {
			let TreeSprite::Tree(Some(look)) = sprite else {
				panic!("flagged trees have a look");
			};
			assert_eq!(look.piece, Piece::Whole);
			assert_eq!(look.fade, 0.05);
		}
		assert_eq!(drawn[2], TreeSprite::NotDrawn);
	}

	#[test]
	fn a_tree_outside_the_window_and_its_margins_is_not_drawn() {
		let mut states = TreeFadeStates::default();
		let mut trees = env(&mut states, true);
		let far = (640.0 + 640.0 + 500.0, 360.0);
		let result =
			trees.look_of_sprite(&sprite("e_americanholly_1_2", false, false), (110, 100, 0), far);
		assert_eq!(result, TreeSprite::NotDrawn);
	}

	/// A tree with its foot `beyond` units outside the right edge of a window whose middle is at `centre` (a panned view has its middle off the
	/// character), with the cull by foot on or off. The tree's picture reaches back into the window (a tall tree's crown is 448 units each way).
	fn tree_beyond_the_right_edge(
		beyond: f32,
		centre: (f32, f32),
		cull_by_foot: bool,
	) -> TreeSprite {
		let mut states = TreeFadeStates::default();
		let character = Character {
			x: 100.5,
			y: 100.5,
			level: 0,
			aiming: true,
			in_vehicle: false,
		};
		let mut trees = TreeEnv::new(
			Some(character),
			RoomFacts::NONE,
			None,
			&mut states,
			TreeOptions {
				outline_on_branches: false,
				crown_cut: false,
				dissolve: false,
				cull_by_foot,
				new_trees_fade_in: true,
				fade_seconds: None,
				zone_centre: centre,
				window_half: (640.0, 360.0),
			},
		);
		let foot = (centre.0 + 640.0 + beyond, centre.1);
		// the square at the east end of its chunk, so the chunk reaches back into the window like the crown does
		trees.look_of_sprite(&sprite("e_redmapleJUMBOXXL_1_0", false, false), (103, 96, 0), foot)
	}

	#[test]
	fn a_tree_whose_foot_is_beyond_the_side_margin_is_not_drawn_in_the_faithful_cull_whatever_its_crown()
	 {
		// The stock draws a tree 300 units beyond the edge and not 450 (TF2, `tf_trace_cull2`), however much of its crown is in the window.
		assert!(matches!(
			tree_beyond_the_right_edge(300.0, (640.0, 360.0), true),
			TreeSprite::Tree(_)
		));
		assert_eq!(tree_beyond_the_right_edge(450.0, (640.0, 360.0), true), TreeSprite::NotDrawn);
	}

	#[test]
	fn a_tree_in_a_chunk_that_does_not_reach_the_window_is_not_drawn_whatever_its_own_place() {
		// the chunk's own rectangle must meet the window: a tree on the west square of a chunk beyond the edge is out although a tree on the
		// east square of the same chunk, whose chunk reaches back, is in (the stock's edge moves with the player's place in the chunk grid)
		let draw_at =
			|square: (i32, i32)| is_drawn_in_window(square, (640.0 + 100.0, 32.0), (640.0, 360.0));
		assert!(draw_at((103, 96)));
		assert!(!draw_at((96, 103)));
	}

	#[test]
	fn the_cull_follows_the_window_when_the_view_is_panned_off_the_character() {
		// The same foot offset from the window's middle decides, wherever the middle is: a pan moves the middle with the camera.
		for centre in [(640.0, 360.0), (1240.0, 360.0), (40.0, 660.0)] {
			assert!(
				matches!(tree_beyond_the_right_edge(300.0, centre, true), TreeSprite::Tree(_)),
				"{centre:?}"
			);
			assert_eq!(
				tree_beyond_the_right_edge(450.0, centre, true),
				TreeSprite::NotDrawn,
				"{centre:?}"
			);
		}
	}

	#[test]
	fn without_the_cull_by_foot_a_tree_is_drawn_while_any_of_its_picture_may_be_in_the_window() {
		for centre in [(640.0, 360.0), (1240.0, 360.0)] {
			assert!(matches!(
				tree_beyond_the_right_edge(450.0, centre, false),
				TreeSprite::Tree(_)
			));
			assert!(matches!(
				tree_beyond_the_right_edge(700.0, centre, false),
				TreeSprite::Tree(_)
			));
		}
	}

	#[test]
	fn an_ordinary_or_jumbo_tree_is_never_cut_in_pieces_whatever_the_rooms_round_it() {
		for name in ["e_americanholly_1_2", "e_redmapleJUMBO_1_1"] {
			let mut states = TreeFadeStates::default();
			let mut trees = env(&mut states, true);
			let look =
				trees.look_of_sprite(&sprite(name, false, false), (104, 100, 0), (640.0, 360.0));
			let TreeSprite::Tree(Some(look)) = look else {
				panic!("a flagged tree has a look");
			};
			assert_eq!(look.piece, Piece::Whole, "{name}");
		}
	}
}
