//! The score that ranks the objects under the pointer (spec: sim/world-interaction.md WI32). The facing term, the faded-wall rule and the kinds the map
//! does not have yet (generators, radios, water fixtures, roofs) are not in it.

use pz_world::{ObjectKind, SquarePos};

use crate::support::host::Host;

/// Every object starts with this score.
const BASE: i32 = 1;
const WINDOW: i32 = 4;
const DOOR: i32 = 6;
const DOOR_NEXT_TO_PLAYER: i32 = 1;
const SAME_ROOM: i32 = 1;
const OTHER_ROOM: i32 = -100_000;
const CURTAIN: i32 = 3;
const LIGHT_SWITCH: i32 = 20;
const BED: i32 = 2;
const CONTAINER: i32 = 10;
const RADIO_OR_TELEVISION: i32 = 20;
const FLOOR_TILE: i32 = -100;
const CUT_WALL: i32 = -2;
/// The distance from the object to the player is taken off, halved.
const DISTANCE_DIVISOR: f32 = 2.0;

/// What the score looks at.
pub struct PickFacts {
	pub kind: ObjectKind,
	pub square: SquarePos,
	pub player: SquarePos,
	pub player_position: [f64; 3],
	pub same_room: bool,
}

fn has_property(
	host: &Host,
	sprite: &str,
	property: &str,
) -> bool {
	let mut sprites = host.client().sprites.borrow_mut();
	let number = sprites.number_of(sprite);
	sprites.get(number).is_some_and(|entry| entry.properties.contains_key(property))
}

/// The first rule of the list for an object that is not a door or a window: what kind of thing it is.
fn kind_bonus(
	host: &Host,
	facts: &PickFacts,
	sprite: &str,
) -> i32 {
	match facts.kind {
		ObjectKind::Curtain => CURTAIN,
		ObjectKind::LightSwitch => LIGHT_SWITCH,
		ObjectKind::Radio | ObjectKind::Television => RADIO_OR_TELEVISION,
		_ if has_property(host, sprite, "bed") => BED,
		_ if has_property(host, sprite, "container") => CONTAINER,
		_ if has_property(host, sprite, "solidfloor") => FLOOR_TILE,
		_ if has_property(host, sprite, "cutW") || has_property(host, sprite, "cutN") => CUT_WALL,
		_ => 0,
	}
}

fn manhattan_distance(facts: &PickFacts) -> f32 {
	let centre = (f64::from(facts.square.x) + 0.5, f64::from(facts.square.y) + 0.5);
	((centre.0 - facts.player_position[0]).abs() + (centre.1 - facts.player_position[1]).abs()) as f32
}

fn next_to_player(facts: &PickFacts) -> bool {
	(facts.square.x - facts.player.x).abs() <= 1 && (facts.square.y - facts.player.y).abs() <= 1
}

/// The score of one object under the pointer.
// pzr:dev D655 no facing term, no faded-wall rule and no generator, water fixture, roof or lamp kinds in the score
pub fn score_of(
	host: &Host,
	facts: &PickFacts,
	sprite: &str,
) -> i32 {
	let by_kind = match facts.kind {
		ObjectKind::Window => WINDOW,
		ObjectKind::Door => {
			DOOR + if next_to_player(facts) {
				DOOR_NEXT_TO_PLAYER
			} else {
				0
			}
		}
		_ => {
			(if facts.same_room {
				SAME_ROOM
			} else {
				OTHER_ROOM
			}) + kind_bonus(host, facts, sprite)
		}
	};
	(BASE + by_kind) - (manhattan_distance(facts) / DISTANCE_DIVISOR) as i32
}
