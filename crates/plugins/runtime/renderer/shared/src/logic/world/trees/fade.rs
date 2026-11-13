//! The fade of the trees near the player, as the stock does it (spec `spec/render/tree-fade.md` TF1 to TF17, edges-and-shadows.md E5, E6): the
//! flag of a tree, the two numbers each tree keeps (its fade value and its crown value), how they move with time, when a tall tree is cut, and
//! what a tree looks like for them. The pixels that fade come from the stock's see-through picture ([`super::mask`]) and are decided by the
//! painter; this module decides everything else.
//!
//! Rules built here: TF2 (state), TF3 and TF4 (the flag), TF8 to TF11 (time), TF12 (the look), TF13 a and b (the cut by a building), TF14 and
//! TF15 (cut and end of cut), TF17 (not here: the target alpha of cut-away squares stays the object's own alpha). Not built because the renderer
//! has no input for them: the aim key and the vehicle (TF3 a and b, TF13 c and d, TF16), TF7 (the cursor's picture and the aim pan).

use std::collections::HashMap;

/// E6, TF9: the fade value of a flagged tree goes down to this and stays.
pub const FADED_ALPHA: f32 = 0.05;
/// E5, TF12: how strongly the outline of a tree in the zone is drawn whatever its fade value, and its grey (25.5 of 255).
pub const OUTLINE_STRENGTH: f32 = 0.8;
pub const OUTLINE_GREY: f32 = 0.1;

/// TF8: the step of a fade or crown value on one drawn frame, times the 30-frame multiplier of the game's clock (0.5 at 60 frames a second and
/// game speed 1).
const STEP_PER_MULTIPLIER: f32 = 0.045;
/// TF8: the step is doubled while the camera character is in a vehicle.
const VEHICLE_STEP_FACTOR: f32 = 2.0;

/// TF4: a tree is flagged only inside this box of screen units round the window's middle: across, and down (the box is longer below).
const BOX_ACROSS: f32 = 1088.0;
const BOX_UP: f32 = 1088.0;
const BOX_DOWN: f32 = 1216.0;
/// TF4: the player's feet are this many units below the window's middle.
const FEET_BELOW_MIDDLE: f32 = 56.0;

/// TF13 a: the circle of squares round the character in which a tall tree is cut near a building (squared), and the squares round the
/// character's floor place that must meet a room.
const CUT_RADIUS_SQUARED: f32 = 81.0;
const ROOM_REACH_SQUARES: i32 = 20;
/// TF13 b: a tall tree east and south of the room's box is cut within this many squares of the box's far corner, or of the character.
const BOX_FAR_CORNER_REACH: i32 = 8;
const IN_ROOM_REACH_SQUARED: f32 = 576.0;

/// The camera character, as the fade rules read it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Character {
	pub x: f64,
	pub y: f64,
	pub level: i32,
	/// TF3 a: the aim key is down. The renderer has no input for it yet: false.
	pub aiming: bool,
	/// TF3 b: the character is in a vehicle. The renderer has no input for it yet: false.
	pub in_vehicle: bool,
}

impl Character {
	fn square(&self) -> (i32, i32) {
		(self.x.floor() as i32, self.y.floor() as i32)
	}
}

/// TF4: whether the screen place of the tree's square lies inside the box round the window's middle.
fn is_in_screen_box(
	square: (i32, i32, i32),
	character: &Character,
) -> bool {
	let across = 64.0 * ((square.0 - square.1) as f32 - (character.x - character.y) as f32);
	let down = 32.0 * ((square.0 + square.1) as f32 - (character.x + character.y) as f32)
		- 192.0 * (square.2 - character.level) as f32
		+ FEET_BELOW_MIDDLE;
	-BOX_ACROSS < across && across < BOX_ACROSS && -BOX_UP < down && down < BOX_DOWN
}

/// TF3: whether a drawn tree is flagged: in the screen box, and either the aim key is down or the character is in a vehicle or the tree's
/// square x and y are not below the floor of the character's float place. Nothing else counts: not the level, the room or the distance.
pub fn is_flagged(
	square: (i32, i32, i32),
	character: &Character,
) -> bool {
	let (floor_x, floor_y) = character.square();
	let on_the_far_side = square.0 >= floor_x && square.1 >= floor_y;
	(character.aiming || character.in_vehicle || on_the_far_side)
		&& is_in_screen_box(square, character)
}

/// TF17: the target alpha of a tall tree on the character's own square (measured 0.66).
pub const COVERING_TARGET: f32 = 0.66;

/// TF13: a tall tree is one whose sprite name contains `XL` (JUMBOXL and JUMBOXXL; never the JUMBO pictures).
pub fn is_tall(sprite_name: &str) -> bool {
	sprite_name.contains("XL")
}

/// TF14: the picture of the trunk piece of a tall tree's picture: `_12` for `_0`, `_13` for `_1` and `_14` for `_2` to `_5`; `None` for a
/// picture that has none.
pub fn trunk_piece_name(sprite_name: &str) -> Option<String> {
	let (stem, number) = sprite_name.rsplit_once('_')?;
	let piece = match number.parse::<u32>().ok()? {
		0 => 12,
		1 => 13,
		2..=5 => 14,
		_ => return None,
	};
	Some(format!("{stem}_{piece}"))
}

/// The bounding box of a room, in squares: left, top, width, height.
pub type RoomBox = (i32, i32, i32, i32);

/// What TF13 needs of the map round the character.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoomFacts {
	/// The box of the room the character is in, or `None` when he is outside.
	pub own_room: Option<RoomBox>,
	/// Some room of the map lies within 20 squares of the character's floor place.
	pub room_near: bool,
}

impl RoomFacts {
	/// No room anywhere: no tall tree is cut by a building.
	pub const NONE: RoomFacts = RoomFacts {
		own_room: None,
		room_near: false,
	};

	/// Reads the facts with `has_room(x, y)` answering whether a square of the character's level has a room, and `room_box` the box of the
	/// room of the character's own square.
	pub fn read(
		character: &Character,
		has_room: impl Fn(i32, i32) -> bool,
		own_room: Option<RoomBox>,
	) -> RoomFacts {
		let (floor_x, floor_y) = character.square();
		let room_near = (floor_x - ROOM_REACH_SQUARES..=floor_x + ROOM_REACH_SQUARES).any(|x| {
			(floor_y - ROOM_REACH_SQUARES..=floor_y + ROOM_REACH_SQUARES).any(|y| has_room(x, y))
		});
		RoomFacts {
			own_room,
			room_near,
		}
	}
}

/// TF13 a and b: whether a tall tree on `square` is cut for the character. (c) aiming and (d) a vehicle are not built.
pub fn is_cut(
	square: (i32, i32, i32),
	character: &Character,
	rooms: &RoomFacts,
) -> bool {
	let (dx, dy) = (square.0 as f32 - character.x as f32, square.1 as f32 - character.y as f32);
	let squared_distance = dx * dx + dy * dy;
	match rooms.own_room {
		None => rooms.room_near && squared_distance <= CUT_RADIUS_SQUARED,
		Some((left, top, width, height)) => {
			let past_the_origin = square.0 >= left && square.1 >= top;
			let near_the_far_corner = square.0 <= left + width + BOX_FAR_CORNER_REACH
				&& square.1 <= top + height + BOX_FAR_CORNER_REACH;
			past_the_origin && (near_the_far_corner || squared_distance <= IN_ROOM_REACH_SQUARED)
		}
	}
}

/// TF2: the two numbers a tree object keeps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TreeValues {
	pub fade: f32,
	pub crown: f32,
}

impl TreeValues {
	/// TF11: an object made new.
	pub const NEW: TreeValues = TreeValues {
		fade: 1.0,
		crown: 0.0,
	};

	/// TF11: the numbers of a tree object the game takes from its pool of trees that were unloaded with their chunk: whole at once.
	pub const RECYCLED: TreeValues = TreeValues {
		fade: 1.0,
		crown: 1.0,
	};

	/// TF9: where the values settle for a flagged or unflagged tree, cut or not; `target` is the tree's target alpha (1, or the hold of TF17).
	pub fn goals(
		flagged: bool,
		cut: bool,
		target: f32,
	) -> TreeValues {
		TreeValues {
			fade: if flagged {
				FADED_ALPHA
			} else {
				target
			},
			crown: if cut {
				0.0
			} else {
				target
			},
		}
	}

	/// TF8 to TF10: the values one drawn frame later, `steps` (down, up) being [`steps_of`].
	pub fn after(
		self,
		goals: TreeValues,
		(down, up): (f32, f32),
	) -> TreeValues {
		let step_for = |value: f32, goal: f32| {
			if goal < value {
				down
			} else {
				up
			}
		};
		TreeValues {
			fade: step_toward(self.fade, goals.fade, step_for(self.fade, goals.fade)),
			crown: step_toward(self.crown, goals.crown, step_for(self.crown, goals.crown)),
		}
	}
}

/// TF8, TF9: a value moved by `step` toward its goal, the last step cut to land on it.
pub fn step_toward(
	value: f32,
	goal: f32,
	step: f32,
) -> f32 {
	if value < goal {
		(value + step).min(goal)
	} else {
		(value - step).max(goal)
	}
}

/// How fast the values move: the step per unit of the 30-frame multiplier, going down (fading out, a value falling toward its goal) and
/// going up (fading in). The stock has one speed for both (TF8); a quicker fade for the clean profile has its own length for each (Q300).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FadeSpeeds {
	pub out_per_multiplier: f32,
	pub in_per_multiplier: f32,
}

/// The game's frame rate the 30-frame multiplier counts in: a multiplier of 1 is one frame of 30 a second.
const MULTIPLIER_FRAMES_PER_SECOND: f32 = 30.0;

impl FadeSpeeds {
	/// TF8: 0.045 per unit of the multiplier both ways, a full fade in 0.70 s.
	pub const STOCK: FadeSpeeds = FadeSpeeds {
		out_per_multiplier: STEP_PER_MULTIPLIER,
		in_per_multiplier: STEP_PER_MULTIPLIER,
	};

	/// A fade that takes `out_seconds` going out and `in_seconds` coming in at game speed 1, whatever the frame rate: the span of the fade,
	/// 1 down to the floor, in the seconds, as steps of the multiplier (30 times the frame time). A length of 0 or less is the stock's.
	pub fn in_seconds(
		out_seconds: f32,
		in_seconds: f32,
	) -> FadeSpeeds {
		let per_multiplier = |seconds: f32| {
			if seconds > 0.0 {
				(1.0 - FADED_ALPHA) / (MULTIPLIER_FRAMES_PER_SECOND * seconds)
			} else {
				STEP_PER_MULTIPLIER
			}
		};
		FadeSpeeds {
			out_per_multiplier: per_multiplier(out_seconds),
			in_per_multiplier: per_multiplier(in_seconds),
		}
	}
}

/// TF8: the steps of one drawn frame for the game's 30-frame multiplier `multiplier`, going down and going up.
pub fn steps_of(
	multiplier: f32,
	in_vehicle: bool,
	speeds: FadeSpeeds,
) -> (f32, f32) {
	let factor = if in_vehicle {
		VEHICLE_STEP_FACTOR
	} else {
		1.0
	};
	(
		speeds.out_per_multiplier * multiplier * factor,
		speeds.in_per_multiplier * multiplier * factor,
	)
}

/// TF8: the step of one drawn frame for the game's 30-frame multiplier `multiplier`, at the stock's speed.
pub fn step_of(
	multiplier: f32,
	in_vehicle: bool,
) -> f32 {
	steps_of(multiplier, in_vehicle, FadeSpeeds::STOCK).0
}

/// The clock of one drawn frame, from the host: the same value for every picture request of the frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TreeClock {
	/// Counts drawn frames: a tree steps once per frame whatever the number of requests.
	pub frame: u64,
	/// The game's 30-frame multiplier of this frame (0.5 at 60 frames a second and game speed 1).
	pub multiplier: f32,
}

/// Which object of a square: the square and the ordinal of the tree among the square's tree objects.
pub type TreeKey = (i32, i32, i32, u8);

#[derive(Debug, Clone, Copy)]
struct Kept {
	values: TreeValues,
	stepped_in: u64,
	/// The values were at their goals when they last stepped.
	settled: bool,
	/// The target alpha of the frame before: TF17 cuts a value to it one frame late.
	target: f32,
}

/// TF2: the numbers of every tree object that has been drawn. Nothing resets them (not a teleport, a zoom change or a pause), and a tree that
/// is not drawn is not touched (TF10).
#[derive(Debug)]
pub struct TreeFadeStates {
	kept: HashMap<TreeKey, Kept>,
	/// The numbers a tree has the first time it is drawn: [`TreeValues::NEW`] for an object the game just made (TF11), or [`TreeValues::RECYCLED`]
	/// for one it takes from its pool of trees of unloaded chunks.
	first: TreeValues,
	/// How fast the values move.
	speeds: FadeSpeeds,
}

impl Default for TreeFadeStates {
	fn default() -> Self {
		Self {
			kept: HashMap::new(),
			first: TreeValues::NEW,
			speeds: FadeSpeeds::STOCK,
		}
	}
}

impl TreeFadeStates {
	/// Sets how fast the values move from now on (the stock's speed, or a quicker fade of the clean profile).
	pub fn set_speeds(
		&mut self,
		speeds: FadeSpeeds,
	) {
		self.speeds = speeds;
	}

	/// Sets what a tree has the first time it is drawn: an object the game just made (crown 0, it fades in, TF11: every tree of the map in the
	/// stock's road trace) or one taken from the pool of trees of unloaded chunks (whole at once). Trees already drawn keep their numbers.
	pub fn set_first_values(
		&mut self,
		fade_in: bool,
	) {
		self.first = if fade_in {
			TreeValues::NEW
		} else {
			TreeValues::RECYCLED
		};
	}

	/// Gives a tree the numbers it already had before the states were kept (a replay of a trace that begins part way through a tree's life).
	pub fn start_from(
		&mut self,
		key: TreeKey,
		values: TreeValues,
	) {
		self.kept.insert(
			key,
			Kept {
				values,
				stepped_in: u64::MAX,
				settled: false,
				target: 1.0,
			},
		);
	}

	/// The values of a drawn tree for this picture. With a clock the tree steps once in each frame (TF8, TF11: a new object starts at
	/// [`TreeValues::NEW`]); without one the picture is the settled one and shows the goals.
	pub fn values_of(
		&mut self,
		key: TreeKey,
		(flagged, cut): (bool, bool),
		target: f32,
		clock: Option<(TreeClock, bool)>,
	) -> TreeValues {
		let Some((clock, in_vehicle)) = clock else {
			return TreeValues::goals(flagged, cut, target);
		};
		let (first, speeds) = (self.first, self.speeds);
		let entry = self.kept.entry(key).or_insert(Kept {
			values: first,
			stepped_in: u64::MAX,
			settled: false,
			target: 1.0,
		});
		if entry.stepped_in != clock.frame {
			// TF17: a value above the tree's target falls to it in the one frame, no step, a frame after the target changed.
			entry.values.crown = entry.values.crown.min(entry.target);
			entry.values.fade = entry.values.fade.min(entry.target);
			// the goal follows a target that rises at once and one that falls a frame late (the trace's B_leave and B_return)
			let goals = TreeValues::goals(flagged, cut, entry.target.max(target));
			entry.values =
				entry.values.after(goals, steps_of(clock.multiplier, in_vehicle, speeds));
			entry.settled = entry.values == goals && target == entry.target;
			entry.target = target;
			entry.stepped_in = clock.frame;
		}
		entry.values
	}

	/// Whether a tree that stepped in `frame` is still on its way to its goals: the picture of the next frame will differ.
	pub fn any_fading_in(
		&self,
		frame: u64,
	) -> bool {
		self.kept.values().any(|kept| kept.stepped_in == frame && !kept.settled)
	}

	/// The fade value of the most faded tree drawn in `frame`: the one number of a trace that follows a tree through its fade (in a scene with a
	/// single tree, that tree's). `None` when no tree was drawn in the frame.
	pub fn most_faded_in(
		&self,
		frame: u64,
	) -> Option<f32> {
		self.kept
			.values()
			.filter(|kept| kept.stepped_in == frame)
			.map(|kept| kept.values.fade)
			.min_by(f32::total_cmp)
	}

	/// How many tree objects are kept.
	pub fn len(&self) -> usize {
		self.kept.len()
	}

	pub fn is_empty(&self) -> bool {
		self.kept.is_empty()
	}
}

/// What a tree is drawn with: the numbers and the facts the painter needs (TF12, TF14, TF15).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TreeLook {
	pub fade: f32,
	pub crown: f32,
	/// The tree is flagged or fading back in: the see-through picture splits its pixels (TF6).
	pub zone: bool,
	/// The dark outline is drawn on the pixels in the zone (E5, TF12).
	pub outline: bool,
	/// Which piece of a cut tree the sprite is (TF14).
	pub piece: Piece,
	/// The window's middle on the world picture, where the see-through picture is centred.
	pub zone_centre: (f32, f32),
	/// Q297: the ramp is drawn as a dissolve (each pixel is whole or at the floor, by a fixed noise against the value), not one alpha.
	pub dissolve: bool,
}

/// TF14: which part of a cut tree a sprite is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
	/// The whole picture: a tree that is not cut.
	Whole,
	/// The crown piece: the tree's own pictures while it is cut, drawn at the lower of the two values everywhere with no outline.
	Crown,
	/// The trunk piece: the stump picture, drawn only while the tree is cut, by the zone rules of the fade value.
	Trunk,
}

/// What the tree object of a square looks like: `None` when it is drawn as any object (not flagged, fade value 1, crown value 1).
pub fn look_of(
	values: TreeValues,
	flagged: bool,
	piece: Piece,
	outline_allowed: bool,
	zone_centre: (f32, f32),
) -> Option<TreeLook> {
	let fading = flagged || values.fade < 1.0;
	let cut_now = piece != Piece::Whole;
	if !fading && values.crown >= 1.0 && !cut_now {
		return None;
	}
	Some(TreeLook {
		fade: values.fade,
		crown: values.crown,
		zone: fading,
		outline: fading && outline_allowed,
		piece,
		zone_centre,
		dissolve: false,
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	fn at(
		x: f64,
		y: f64,
	) -> Character {
		Character {
			x,
			y,
			level: 0,
			aiming: false,
			in_vehicle: false,
		}
	}

	#[test]
	fn the_flag_reads_the_floor_of_the_floats_and_nothing_else() {
		// TF3 section C: the tree at (fx, fy + 3) is flagged at fx + 0.02, fx + 0.98 and fx - 0.02 (the player's square is then fx - 1) and not at
		// fx + 1.02 ... for x: the tree on the player's square column
		let tree = (100, 103, 0);
		assert!(is_flagged(tree, &at(100.02, 100.5)));
		assert!(is_flagged(tree, &at(100.98, 100.5)));
		assert!(is_flagged(tree, &at(99.98, 100.5)));
		assert!(!is_flagged(tree, &at(101.02, 100.5)));
		let beside = (103, 100, 0);
		assert!(is_flagged(beside, &at(100.5, 100.02)));
		assert!(!is_flagged(beside, &at(100.5, 101.02)));
	}

	#[test]
	fn aiming_or_a_vehicle_flags_trees_on_every_side_inside_the_box() {
		let behind = (97, 97, 0);
		let mut character = at(100.5, 100.5);
		assert!(!is_flagged(behind, &character));
		character.aiming = true;
		assert!(is_flagged(behind, &character));
		character.aiming = false;
		character.in_vehicle = true;
		assert!(is_flagged(behind, &character));
	}

	#[test]
	fn the_box_reaches_16_squares_east_and_not_17_and_18_south_east_and_not_20() {
		let mut character = at(100.5, 100.5);
		character.aiming = true;
		assert!(is_flagged((116, 100, 0), &character));
		assert!(!is_flagged((117, 100, 0), &character));
		assert!(is_flagged((109, 109, 0), &character));
		assert!(!is_flagged((120, 120, 0), &character));
	}

	#[test]
	fn the_level_does_not_stop_the_flag() {
		let character = Character {
			level: 1,
			..at(100.5, 100.5)
		};
		assert!(is_flagged((101, 101, 0), &character));
	}

	#[test]
	fn a_fade_takes_43_frames_at_the_step_of_60_frames_a_second_and_goes_both_ways_at_the_same_speed()
	 {
		let step = step_of(0.5, false);
		assert!((step - 0.0225).abs() < 1e-7);
		let goals = TreeValues::goals(true, false, 1.0);
		let mut values = TreeValues {
			fade: 1.0,
			crown: 1.0,
		};
		let mut frames = 0;
		while values.fade > FADED_ALPHA {
			values = values.after(goals, (step, step));
			frames += 1;
		}
		assert_eq!(frames, 43);
		assert_eq!(values.fade, FADED_ALPHA);
		let mut back = 0;
		while values.fade < 1.0 {
			values = values.after(TreeValues::goals(false, false, 1.0), (step, step));
			back += 1;
		}
		assert_eq!(back, 43);
	}

	#[test]
	fn the_step_doubles_in_a_vehicle_and_follows_the_multiplier() {
		assert!((step_of(0.5, true) - 0.045).abs() < 1e-7);
		assert!((step_of(0.25, false) - 0.01125).abs() < 1e-7);
		assert!((step_of(2.5, false) - 0.1125).abs() < 1e-7);
	}

	#[test]
	fn a_new_tree_fades_in_over_about_44_frames_and_steps_once_per_frame_whatever_the_requests() {
		let mut states = TreeFadeStates::default();
		let key = (1, 2, 0, 0);
		let clock = |frame| {
			Some((
				TreeClock {
					frame,
					multiplier: 0.5,
				},
				false,
			))
		};
		let first = states.values_of(key, (false, false), 1.0, clock(0));
		assert!((first.crown - 0.0225).abs() < 1e-6);
		let again = states.values_of(key, (false, false), 1.0, clock(0));
		assert_eq!(first, again);
		let mut last = first;
		for frame in 1..45 {
			last = states.values_of(key, (false, false), 1.0, clock(frame));
		}
		assert_eq!(last.crown, 1.0);
		assert!(states.values_of(key, (false, false), 1.0, clock(45)).crown == 1.0);
	}

	/// The probe of a trace is the fade of the most faded tree drawn in the frame, and nothing when none was drawn.
	#[test]
	fn the_most_faded_tree_of_the_frame_is_the_one_a_trace_follows() {
		let mut states = TreeFadeStates::default();
		states.set_first_values(false);
		let clock = |frame| {
			Some((
				TreeClock {
					frame,
					multiplier: 0.5,
				},
				false,
			))
		};
		assert_eq!(states.most_faded_in(1), None);
		states.values_of((1, 1, 0, 0), (true, false), 1.0, clock(1));
		states.values_of((2, 2, 0, 0), (false, false), 1.0, clock(1));
		let probe = states.most_faded_in(1).expect("two trees were drawn");
		assert!((probe - (1.0 - 0.0225)).abs() < 1e-6, "the flagged tree stepped once");
		assert_eq!(states.most_faded_in(2), None, "no tree was drawn in frame 2");
	}

	#[test]
	fn a_tree_that_comes_whole_is_whole_the_first_time_it_is_drawn_and_fades_out_from_there_when_flagged()
	 {
		let mut states = TreeFadeStates::default();
		states.set_first_values(false);
		let clock = |frame| {
			Some((
				TreeClock {
					frame,
					multiplier: 0.5,
				},
				false,
			))
		};
		let unflagged = states.values_of((1, 2, 0, 0), (false, false), 1.0, clock(0));
		assert_eq!(unflagged, TreeValues::RECYCLED, "no fade-in for a tree coming into view");
		let flagged = states.values_of((3, 4, 0, 0), (true, false), 1.0, clock(0));
		assert_eq!(flagged.crown, 1.0);
		assert!((flagged.fade - 0.9775).abs() < 1e-6, "{}", flagged.fade);
	}

	/// How long, in seconds, a tree takes to go from `start` to its goal at `fps` frames a second, the clock the way a host gives it.
	fn seconds_to_settle(
		speeds: FadeSpeeds,
		fps: f32,
		flagged: bool,
		start: TreeValues,
	) -> f32 {
		let mut states = TreeFadeStates::default();
		states.set_speeds(speeds);
		states.start_from((1, 1, 0, 0), start);
		let multiplier = MULTIPLIER_FRAMES_PER_SECOND / fps;
		let goals = TreeValues::goals(flagged, false, 1.0);
		for frame in 0..10_000u64 {
			let clock = Some((
				TreeClock {
					frame,
					multiplier,
				},
				false,
			));
			if states.values_of((1, 1, 0, 0), (flagged, false), 1.0, clock) == goals {
				return (frame + 1) as f32 / fps;
			}
		}
		panic!("never settles");
	}

	#[test]
	fn a_quick_fade_takes_the_asked_seconds_going_out_and_coming_in_at_any_frame_rate() {
		let speeds = FadeSpeeds::in_seconds(0.25, 0.5);
		let whole = TreeValues {
			fade: 1.0,
			crown: 1.0,
		};
		let faded = TreeValues {
			fade: FADED_ALPHA,
			crown: 1.0,
		};
		for fps in [30.0, 60.0, 144.0] {
			let one_frame = 1.5 / fps; // the last step is cut to land, so a frame more or less
			let out = seconds_to_settle(speeds, fps, true, whole);
			let back_in = seconds_to_settle(speeds, fps, false, faded);
			assert!((out - 0.25).abs() <= one_frame, "out {out} at {fps}");
			assert!((back_in - 0.5).abs() <= one_frame, "in {back_in} at {fps}");
		}
	}

	#[test]
	fn a_new_tree_appears_over_the_fade_in_length() {
		let speeds = FadeSpeeds::in_seconds(0.25, 0.5);
		for fps in [30.0, 60.0, 144.0] {
			let seconds = seconds_to_settle(speeds, fps, false, TreeValues::NEW);
			// the crown value goes from 0 (not the floor 0.05), so a little longer than a fade of the span 1 to 0.05
			assert!((seconds - 0.5 / 0.95).abs() <= 1.5 / fps, "{seconds} at {fps}");
		}
	}

	#[test]
	fn the_stock_speeds_are_the_stocks_and_a_zero_length_asks_for_them() {
		assert_eq!(FadeSpeeds::in_seconds(0.0, -1.0), FadeSpeeds::STOCK);
		let stock = seconds_to_settle(FadeSpeeds::STOCK, 60.0, true, TreeValues::RECYCLED);
		assert!((stock - 0.7).abs() < 0.03, "{stock}");
	}

	#[test]
	fn a_tree_is_fading_until_it_reaches_its_goals() {
		let mut states = TreeFadeStates::default();
		let key = (1, 1, 0, 0);
		for frame in 0..200 {
			let clock = Some((
				TreeClock {
					frame,
					multiplier: 0.5,
				},
				false,
			));
			states.values_of(key, (true, false), 1.0, clock);
			assert_eq!(states.any_fading_in(frame), frame < 44, "frame {frame}");
		}
	}

	#[test]
	fn without_a_clock_the_picture_is_the_settled_one() {
		let mut states = TreeFadeStates::default();
		let goals = TreeValues::goals(true, true, 1.0);
		assert_eq!(states.values_of((0, 0, 0, 0), (true, true), 1.0, None), goals);
		assert!(states.is_empty());
	}

	#[test]
	fn the_cut_circle_is_9_squares_round_the_character_near_a_building_and_only_there() {
		let character = at(100.5, 100.5);
		let near = RoomFacts {
			own_room: None,
			room_near: true,
		};
		assert!(is_cut((100 + 8, 100, 0), &character, &near));
		assert!(!is_cut((100 + 12, 100, 0), &character, &near));
		assert!(!is_cut((103, 100, 0), &character, &RoomFacts::NONE));
	}

	#[test]
	fn inside_a_room_a_tall_tree_north_or_west_of_the_rooms_box_is_never_cut() {
		let character = at(10697.5, 9383.5);
		let inside = RoomFacts {
			own_room: Some((10692, 9381, 8, 6)),
			room_near: true,
		};
		assert!(is_cut((10695, 9385, 0), &character, &inside));
		assert!(is_cut((10692, 9381, 0), &character, &inside));
		assert!(!is_cut((10691, 9385, 0), &character, &inside));
		assert!(!is_cut((10695, 9380, 0), &character, &inside));
		assert!(!is_cut((10695, 9379, 0), &character, &inside));
	}

	#[test]
	fn only_the_xl_pictures_are_tall() {
		assert!(is_tall("e_redmapleJUMBOXXL_1_0"));
		assert!(is_tall("e_redmapleJUMBOXL_1_3"));
		assert!(!is_tall("e_redmapleJUMBO_1_1"));
		assert!(!is_tall("e_americanholly_1_2"));
	}

	#[test]
	fn a_tree_that_is_whole_has_no_look_and_a_flagged_or_fading_one_has() {
		let whole = TreeValues {
			fade: 1.0,
			crown: 1.0,
		};
		let positions = (0.0, 0.0);
		assert_eq!(look_of(whole, false, Piece::Whole, true, positions), None);
		let faded = look_of(
			TreeValues {
				fade: 0.5,
				crown: 1.0,
			},
			false,
			Piece::Whole,
			true,
			positions,
		)
		.expect("fading back in");
		assert!(faded.zone && faded.outline);
		assert!(look_of(whole, true, Piece::Whole, true, positions).is_some());
		assert!(look_of(whole, false, Piece::Crown, true, positions).is_some());
	}
}
