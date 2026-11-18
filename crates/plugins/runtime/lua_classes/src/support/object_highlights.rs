//! The highlight flags and colours that scripts set on objects, per object and per local player (spec: render/object-highlight.md OH1 to OH6).
//!
//! An object holds, for each of the four local players, whether it is highlighted, the colour of the highlight, whether it is outlined, whether the
//! outline is attached, and the outline's colour. A setter without a player index sets all four; with an index, that one. A highlight set to last one
//! render answers true through two renders and is then off, and is drawn in the first picture only; the world's pictures take the list of highlighted and
//! outlined objects once a frame ([`ObjectHighlights::take_for_render`]).

use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Instant;

use pz_world::{HighlightLook, OutlineLook};

use crate::support::target::Target;

/// How many local players an object keeps flags for.
pub const PLAYER_SLOTS: usize = 4;
/// The colour of a highlight until a script sets another (measured, tests/oracle/ui/probes/HL_tint.lua).
pub const DEFAULT_HIGHLIGHT_COLOUR: [f32; 4] = [0.9, 1.0, 0.0, 1.0];
/// The outline colour until a script sets another: opaque white, packed as the stock packs it (alpha, blue, green, red from the top byte).
pub const DEFAULT_OUTLINE_COLOUR: i32 = -1;
// pzr:dev D1552 a highlight set for one render answers true through two frames and is drawn in the first picture only; the stock's count of pictures is the game's code read, not measured
/// How many frames a highlight set "for one render" answers true in (measured: the flag reads true through the next frame's read and false after it).
const RENDERS_OF_A_ONE_RENDER_HIGHLIGHT: u8 = 2;
/// One colour channel as a byte.
const CHANNEL_MAX: f32 = 255.0;
/// The blink value falls and rises by this much every 30th of a second between its bounds (spec: render/object-highlight.md OH13; read from the game's code, not measured).
const BLINK_STEP: f32 = 0.07;
const BLINK_STEPS_PER_SECOND: f32 = 30.0;
const BLINK_LOW: f32 = 0.15;
const BLINK_HIGH: f32 = 1.0;

/// Which players a setter acts on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Players {
	All,
	One(usize),
}

impl Players {
	/// The players of an optional index argument: none names all, an index out of range names nobody.
	pub fn of(index: Option<i32>) -> Players {
		match index {
			None => Players::All,
			Some(index) => Players::One(usize::try_from(index).unwrap_or(PLAYER_SLOTS)),
		}
	}

	fn slots(self) -> std::ops::Range<usize> {
		match self {
			Players::All => 0..PLAYER_SLOTS,
			Players::One(slot) if slot < PLAYER_SLOTS => slot..slot + 1,
			Players::One(_) => 0..0,
		}
	}
}

/// What an object holds for one player.
#[derive(Clone, Copy, Debug)]
struct PlayerHighlight {
	on: bool,
	/// The frames the flag still answers true in when it was set for one render; zero when it lasts until a script turns it off.
	renders_left: u8,
	/// A highlight set for one render was drawn in a picture already: it is drawn in one picture only.
	drawn: bool,
	colour: [f32; 4],
	outline: bool,
	outline_attached: bool,
	outline_colour: i32,
	/// The tint's strength follows the blink value.
	blinks: bool,
	/// The outline colour's alpha follows the blink value.
	outline_blinks: bool,
}

impl PlayerHighlight {
	/// Whether the tint is drawn in the next picture: a held highlight in every picture, one set for one render in the first.
	fn is_drawn_next(&self) -> bool {
		self.on && (self.renders_left == 0 || !self.drawn)
	}

	/// A frame was drawn: a highlight set for one render answers false after the second.
	fn count_a_render(&mut self) {
		if self.on && self.renders_left > 0 {
			self.renders_left -= 1;
			self.on = self.renders_left > 0;
		}
	}
}

impl PlayerHighlight {
	/// How the object is drawn for this player in the next picture, with the blink value the picture has.
	fn look_for_render(
		&self,
		blink: f32,
	) -> HighlightLook {
		let faded = |mut rgba: [f32; 4], blinks: bool| {
			if blinks {
				rgba[3] *= blink;
			}
			rgba
		};
		HighlightLook {
			tint: self.is_drawn_next().then(|| faded(self.colour, self.blinks)),
			outline: self.outline.then(|| OutlineLook {
				rgba: faded(unpack_outline_colour(self.outline_colour), self.outline_blinks),
				attached: self.outline_attached,
			}),
		}
	}
}

impl Default for PlayerHighlight {
	fn default() -> PlayerHighlight {
		PlayerHighlight {
			on: false,
			renders_left: 0,
			drawn: false,
			colour: DEFAULT_HIGHLIGHT_COLOUR,
			outline: false,
			outline_attached: false,
			outline_colour: DEFAULT_OUTLINE_COLOUR,
			blinks: false,
			outline_blinks: false,
		}
	}
}

/// The four players' highlights of one object.
#[derive(Clone, Copy, Debug, Default)]
struct HeldHighlight {
	players: [PlayerHighlight; PLAYER_SLOTS],
}

/// The value the blinking highlights are multiplied by: it falls from 1 to its low bound and rises back, a step every 30th of a second.
#[derive(Clone, Copy, Debug)]
struct Blink {
	value: f32,
	falling: bool,
	/// The time since the last whole step, in seconds.
	pending: f32,
}

impl Default for Blink {
	fn default() -> Blink {
		Blink {
			value: BLINK_HIGH,
			falling: true,
			pending: 0.0,
		}
	}
}

impl Blink {
	fn advance(
		&mut self,
		seconds: f32,
	) {
		self.pending += seconds * BLINK_STEPS_PER_SECOND;
		while self.pending >= 1.0 {
			self.pending -= 1.0;
			self.step();
		}
	}

	fn step(&mut self) {
		if self.falling {
			self.value -= BLINK_STEP;
			if self.value <= BLINK_LOW {
				self.value = BLINK_LOW;
				self.falling = false;
			}
		} else {
			self.value += BLINK_STEP;
			if self.value >= BLINK_HIGH {
				self.value = BLINK_HIGH;
				self.falling = true;
			}
		}
	}
}

/// The highlights scripts hold on the objects of one host.
#[derive(Default)]
pub struct ObjectHighlights {
	objects: RefCell<HashMap<Target, HeldHighlight>>,
	blink: RefCell<Blink>,
	/// When the blink value was last advanced by the clock.
	blink_clock: RefCell<Option<Instant>>,
}

/// An object that is highlighted or outlined for a player, with how it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Highlighted {
	pub target: Target,
	pub look: HighlightLook,
}

impl ObjectHighlights {
	/// Sets the highlight flag of the players; `for_one_render` lets it last through two renders only.
	pub fn set_highlighted(
		&self,
		target: Target,
		players: Players,
		on: bool,
		for_one_render: bool,
	) {
		self.change(target, players, |player| {
			player.on = on;
			player.drawn = false;
			player.renders_left = if on && for_one_render {
				RENDERS_OF_A_ONE_RENDER_HIGHLIGHT
			} else {
				0
			};
		});
	}

	/// Whether the object is highlighted for the player, or for any player when none is named.
	pub fn is_highlighted(
		&self,
		target: Target,
		player: Option<usize>,
	) -> bool {
		self.any(target, player, |held| held.on)
	}

	pub fn set_colour(
		&self,
		target: Target,
		players: Players,
		rgba: [f32; 4],
	) {
		self.change(target, players, |player| player.colour = rgba);
	}

	/// The highlight colour the player's slot holds.
	pub fn colour(
		&self,
		target: Target,
		player: usize,
	) -> [f32; 4] {
		self.read(target, player, |held| held.colour).unwrap_or(DEFAULT_HIGHLIGHT_COLOUR)
	}

	pub fn set_outline(
		&self,
		target: Target,
		players: Players,
		on: bool,
	) {
		self.change(target, players, |player| player.outline = on);
	}

	pub fn is_outlined(
		&self,
		target: Target,
		player: Option<usize>,
	) -> bool {
		self.any(target, player, |held| held.outline)
	}

	/// Sets whether the players' tint blinks with the blink value.
	pub fn set_blinks(
		&self,
		target: Target,
		players: Players,
		on: bool,
	) {
		self.change(target, players, |player| player.blinks = on);
	}

	/// Sets whether the players' outline colour blinks with the blink value.
	pub fn set_outline_blinks(
		&self,
		target: Target,
		players: Players,
		on: bool,
	) {
		self.change(target, players, |player| player.outline_blinks = on);
	}

	// pzr:dev D1555 the blink value runs on the wall clock, where the game scales its step by the time multiplier
	/// Lets the blink value run for the time since the last call.
	pub fn advance_blink_by_clock(&self) {
		let now = Instant::now();
		let before = self.blink_clock.borrow_mut().replace(now);
		if let Some(before) = before {
			self.advance_blink(now.duration_since(before).as_secs_f32());
		}
	}

	/// Lets the blink value run for `seconds` of the clock the pictures follow.
	pub fn advance_blink(
		&self,
		seconds: f32,
	) {
		self.blink.borrow_mut().advance(seconds);
	}

	pub fn set_outline_attached(
		&self,
		target: Target,
		players: Players,
		on: bool,
	) {
		self.change(target, players, |player| player.outline_attached = on);
	}

	pub fn is_outline_attached(
		&self,
		target: Target,
		player: Option<usize>,
	) -> bool {
		self.any(target, player, |held| held.outline_attached)
	}

	pub fn set_outline_colour(
		&self,
		target: Target,
		players: Players,
		rgba: [f32; 4],
	) {
		self.change(target, players, |player| player.outline_colour = pack_outline_colour(rgba));
	}

	/// The packed outline colour of the player's slot.
	pub fn outline_colour(
		&self,
		target: Target,
		player: usize,
	) -> i32 {
		self.read(target, player, |held| held.outline_colour).unwrap_or(DEFAULT_OUTLINE_COLOUR)
	}

	/// The objects highlighted or outlined for a player, with how each is drawn, for the picture of this frame. A highlight set for one render is
	/// drawn in the first picture only, and every player's count of such a flag runs one frame (one picture is drawn).
	pub fn take_for_render(
		&self,
		player: usize,
	) -> Vec<Highlighted> {
		let mut seen = Vec::new();
		let blink = self.blink.borrow().value;
		let mut objects = self.objects.borrow_mut();
		for (target, object) in objects.iter_mut() {
			if let Some(held) = object.players.get_mut(player) {
				let look = held.look_for_render(blink);
				if look.tint.is_some() || look.outline.is_some() {
					seen.push(Highlighted {
						target: *target,
						look,
					});
				}
				held.drawn = held.on;
			}
			for held in object.players.iter_mut() {
				held.count_a_render();
			}
		}
		seen
	}

	fn change(
		&self,
		target: Target,
		players: Players,
		set: impl Fn(&mut PlayerHighlight),
	) {
		let mut objects = self.objects.borrow_mut();
		let object = objects.entry(target).or_default();
		for slot in players.slots() {
			set(&mut object.players[slot]);
		}
	}

	fn read<T>(
		&self,
		target: Target,
		player: usize,
		get: impl Fn(&PlayerHighlight) -> T,
	) -> Option<T> {
		let objects = self.objects.borrow();
		objects.get(&target)?.players.get(player).map(get)
	}

	fn any(
		&self,
		target: Target,
		player: Option<usize>,
		get: impl Fn(&PlayerHighlight) -> bool,
	) -> bool {
		let objects = self.objects.borrow();
		let Some(object) = objects.get(&target) else {
			return false;
		};
		match player {
			Some(player) => object.players.get(player).is_some_and(get),
			None => object.players.iter().any(get),
		}
	}
}

/// The outline colour as one number: alpha in the top byte, then blue, green and red, each channel cut to a whole byte (measured: 0.2, 0.4, 0.6, 0.8 gives
/// 0xCC996633 and a half gives 0x7F).
pub fn pack_outline_colour(rgba: [f32; 4]) -> i32 {
	let byte = |channel: f32| (channel.clamp(0.0, 1.0) * CHANNEL_MAX) as u32;
	let [red, green, blue, alpha] = rgba;
	((byte(alpha) << 24) | (byte(blue) << 16) | (byte(green) << 8) | byte(red)) as i32
}

/// The colour a packed outline colour stands for: each byte over 255.
pub fn unpack_outline_colour(packed: i32) -> [f32; 4] {
	let bits = packed as u32;
	let channel = |shift: u32| ((bits >> shift) & 0xFF) as f32 / CHANNEL_MAX;
	[channel(0), channel(8), channel(16), channel(24)]
}

#[cfg(test)]
mod tests {
	use super::*;

	const OBJECT: Target = Target::Object(7);

	#[test]
	fn a_setter_without_an_index_sets_every_player_and_with_one_sets_that_player() {
		let held = ObjectHighlights::default();
		held.set_highlighted(OBJECT, Players::All, true, false);
		assert!((0..PLAYER_SLOTS).all(|player| held.is_highlighted(OBJECT, Some(player))));
		held.set_highlighted(OBJECT, Players::One(0), false, false);
		assert!(held.is_highlighted(OBJECT, None), "player 1 still holds it");
		assert!(!held.is_highlighted(OBJECT, Some(0)));
		held.set_highlighted(OBJECT, Players::All, false, false);
		assert!(!held.is_highlighted(OBJECT, None));
	}

	#[test]
	fn the_blink_value_falls_to_its_low_bound_and_rises_back() {
		let mut blink = Blink::default();
		blink.advance(1.0 / 30.0);
		assert!((blink.value - 0.93).abs() < 1e-5);
		blink.advance(1.0);
		assert!(blink.value < 0.93 && blink.value >= BLINK_LOW);
		let mut low = Blink::default();
		for _ in 0..13 {
			low.step();
		}
		assert!((low.value - BLINK_LOW).abs() < 1e-6 && !low.falling);
		low.step();
		assert!((low.value - 0.22).abs() < 1e-5);
	}

	#[test]
	fn a_blinking_tint_and_outline_take_the_blink_value_as_their_strength() {
		let held = ObjectHighlights::default();
		held.set_highlighted(OBJECT, Players::All, true, false);
		held.set_outline(OBJECT, Players::All, true);
		held.set_blinks(OBJECT, Players::All, true);
		held.advance_blink(1.0 / 30.0);
		let look = held.take_for_render(0)[0].look;
		assert!((look.tint.expect("tinted")[3] - 0.93).abs() < 1e-5);
		assert_eq!(look.outline.expect("outlined").rgba[3], 1.0, "the outline did not ask to blink");
		held.set_outline_blinks(OBJECT, Players::All, true);
		let look = held.take_for_render(0)[0].look;
		assert!((look.outline.expect("outlined").rgba[3] - 0.93).abs() < 1e-5);
	}

	#[test]
	fn a_highlight_for_one_render_answers_true_through_two_frames_and_is_drawn_in_the_first_picture_only() {
		let held = ObjectHighlights::default();
		held.set_highlighted(OBJECT, Players::All, true, true);
		assert!(held.is_highlighted(OBJECT, None));
		assert_eq!(held.take_for_render(0).len(), 1, "drawn in the first picture");
		assert!(held.is_highlighted(OBJECT, None), "still true in the next frame's read");
		assert!(held.take_for_render(0).is_empty(), "not drawn in the second");
		assert!(!held.is_highlighted(OBJECT, None));
		assert!(held.take_for_render(0).is_empty());
	}

	#[test]
	fn a_highlight_set_again_every_frame_is_drawn_every_frame() {
		let held = ObjectHighlights::default();
		for _ in 0..4 {
			held.set_highlighted(OBJECT, Players::All, true, true);
			assert_eq!(held.take_for_render(0).len(), 1);
		}
	}

	#[test]
	fn an_outline_alone_is_drawn_with_the_colour_that_was_set_and_no_tint() {
		let held = ObjectHighlights::default();
		held.set_outline(OBJECT, Players::One(0), true);
		held.set_outline_attached(OBJECT, Players::One(0), true);
		held.set_outline_colour(OBJECT, Players::One(0), [0.5, 1.0, 1.0, 1.0]);
		let taken = held.take_for_render(0);
		assert_eq!(taken.len(), 1);
		assert_eq!(taken[0].look.tint, None);
		let outline = taken[0].look.outline.expect("outlined");
		assert!(outline.attached);
		assert!((outline.rgba[0] - 127.0 / 255.0).abs() < 1e-6, "the colour is cut to bytes: {outline:?}");
		assert!(held.take_for_render(1).is_empty(), "another player's picture does not draw it");
	}

	#[test]
	fn a_lasting_highlight_is_seen_in_every_render_until_turned_off() {
		let held = ObjectHighlights::default();
		held.set_highlighted(OBJECT, Players::All, true, false);
		for _ in 0..5 {
			assert_eq!(held.take_for_render(0).len(), 1);
		}
		held.set_highlighted(OBJECT, Players::All, false, false);
		assert!(held.take_for_render(0).is_empty());
	}

	#[test]
	fn the_render_list_is_the_players_own() {
		let held = ObjectHighlights::default();
		held.set_highlighted(OBJECT, Players::One(1), true, false);
		assert!(held.take_for_render(0).is_empty());
		assert_eq!(held.take_for_render(1).len(), 1);
	}

	#[test]
	fn the_default_colour_is_yellow_green_and_a_set_colour_is_per_player() {
		let held = ObjectHighlights::default();
		assert_eq!(held.colour(OBJECT, 0), [0.9, 1.0, 0.0, 1.0]);
		held.set_colour(OBJECT, Players::One(0), [0.7, 0.2, 0.3, 0.9]);
		assert_eq!(held.colour(OBJECT, 0), [0.7, 0.2, 0.3, 0.9]);
		assert_eq!(held.colour(OBJECT, 1), DEFAULT_HIGHLIGHT_COLOUR);
		held.set_colour(OBJECT, Players::All, [1.0, 0.5, 0.25, 1.0]);
		assert_eq!(held.colour(OBJECT, 3), [1.0, 0.5, 0.25, 1.0]);
	}

	#[test]
	fn the_outline_colour_is_packed_alpha_blue_green_red() {
		assert_eq!(pack_outline_colour([0.2, 0.4, 0.6, 0.8]), -862362061);
		assert_eq!(pack_outline_colour([1.0, 0.0, 0.0, 1.0]), -16776961);
		assert_eq!(pack_outline_colour([0.0, 1.0, 0.0, 1.0]), -16711936);
		assert_eq!(pack_outline_colour([0.0, 0.0, 1.0, 0.5]), 2147418112);
		let held = ObjectHighlights::default();
		assert_eq!(held.outline_colour(OBJECT, 0), -1);
		held.set_outline_colour(OBJECT, Players::One(1), [1.0, 0.0, 0.0, 1.0]);
		assert_eq!(held.outline_colour(OBJECT, 1), -16776961);
		assert_eq!(held.outline_colour(OBJECT, 0), -1);
	}

	#[test]
	fn the_outline_flags_are_per_player() {
		let held = ObjectHighlights::default();
		held.set_outline(OBJECT, Players::One(1), true);
		assert!(held.is_outlined(OBJECT, None));
		assert!(held.is_outlined(OBJECT, Some(1)));
		assert!(!held.is_outlined(OBJECT, Some(0)));
		held.set_outline_attached(OBJECT, Players::All, true);
		assert!(held.is_outline_attached(OBJECT, Some(3)));
	}
}
