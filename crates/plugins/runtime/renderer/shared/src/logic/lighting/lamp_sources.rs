//! Which of a picture's lamps shine, and the sources and room lights they make (`spec/render/lighting-sources.md` LT3 to LT6,
//! `lighting-switches.md` LS-S1 to LS-S8).

use std::collections::{BTreeMap, BTreeSet};

use pz_light::{Light, LightSource};

use crate::world::{LampFact, LampKind};

/// LT5, Li17: the colour a lit room's squares are given, whatever the distance to the light (bytes).
pub const ROOM_LIGHT: Light = Light::new(229, 216, 209);
/// LS-S1: the chance that a room's light is on when a world starts, one in four.
const ROOMS_LIT_ONE_IN: u64 = 4;
/// The state of a switch a scene lists, by its square and level.
pub type SwitchStates = BTreeMap<(i32, i32, i32), bool>;

/// What decides whether the lamps of a picture shine.
#[derive(Debug, Clone, Copy)]
pub struct LampRules<'a> {
	/// The states the picture's scene lists for its switches; a switch not listed has the state the world gives it.
	pub listed: &'a SwitchStates,
	/// A room switch the scene does not list counts as off: the stock rolled its rooms unseeded, so a golden picture's room lights cannot be
	/// reproduced from the seed, and a scene lists the ones it can tell.
	pub unlisted_rooms_are_dark: bool,
	/// The text of the world's seed, which fixes the room lights a new world starts with.
	pub seed_text: &'a str,
	/// The night is strong enough for street lights (LS-S7).
	pub street_lights_are_on: bool,
}

/// The sources and the lit rooms of the lamps of one level.
#[derive(Debug, Default)]
pub struct LampLight {
	/// The lamps that are light switches: their light reads as the ground does at the edge of what the player has seen (`lighting.md` Li15).
	pub switched: Vec<LightSource>,
	/// The other lights of the level (fixtures): plain sources, which light squares the player has not seen (LT14).
	pub plain: Vec<LightSource>,
	pub lit_rooms: BTreeSet<i64>,
}

/// LS-S1: whether a room's light is on in a world that has not changed it. A room is lit in one of four, the same for all its switches
/// and the same on every start of the world.
// pzr:dev D210 the room lights of a new world are drawn from the world's seed and the room, so a seed gives the same lit rooms every time; the stock draws them unseeded (one in four either way)
pub fn room_starts_lit(
	seed_text: &str,
	room: i64,
) -> bool {
	fnv(seed_text.as_bytes(), room as u64).is_multiple_of(ROOMS_LIT_ONE_IN)
}

fn fnv(
	text: &[u8],
	salt: u64,
) -> u64 {
	let mut hash = 0xcbf2_9ce4_8422_2325_u64 ^ salt.wrapping_mul(0x9e37_79b9_7f4a_7c15);
	for &byte in text {
		hash ^= u64::from(byte);
		hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
	}
	hash ^ (hash >> 29)
}

/// The lamps of `level` that shine: `is_seen` says whether the player has seen a square.
pub fn lamp_light<'a>(
	lamps: impl IntoIterator<Item = &'a LampFact>,
	level: i32,
	rules: &LampRules<'_>,
	is_seen: &dyn Fn(i32, i32) -> bool,
) -> LampLight {
	let mut light = LampLight::default();
	for lamp in lamps {
		let activated = is_activated(lamp, level, rules);
		let shines = activated && has_power(lamp) && lamp_is_in_the_dark(lamp, rules);
		match lamp.kind {
			LampKind::Lamp if shines && is_seen(lamp.place.0, lamp.place.1) => {
				light.switched.push(LightSource::of_tile(lamp.place, lamp.colour, lamp.radius));
			}
			LampKind::RoomSwitch if shines => {
				light.lit_rooms.extend(lamp.room);
			}
			LampKind::Fixture if has_power(lamp) && lamp_is_in_the_dark(lamp, rules) => {
				light.plain.push(LightSource::of_tile(lamp.place, lamp.colour, lamp.radius));
			}
			_ => {}
		}
	}
	light
}

/// The switch's state: the scene's when it lists one, else the world's for a lamp and the room's roll for a room switch.
fn is_activated(
	lamp: &LampFact,
	level: i32,
	rules: &LampRules<'_>,
) -> bool {
	if let Some(&listed) = rules.listed.get(&(lamp.place.0, lamp.place.1, level)) {
		return listed;
	}
	match lamp.kind {
		LampKind::Lamp | LampKind::Fixture => lamp.is_on,
		LampKind::RoomSwitch => {
			!rules.unlisted_rooms_are_dark
				&& lamp.room.is_some_and(|room| room_starts_lit(rules.seed_text, room))
		}
	}
}

/// LS-S5, LT6: before the shut-off the grid reaches a lamp inside a building, on a building's roof edge, or a street lamp.
fn has_power(lamp: &LampFact) -> bool {
	lamp.has_grid_power || lamp.is_street_light
}

/// LS-S7: a street light shines at night only.
fn lamp_is_in_the_dark(
	lamp: &LampFact,
	rules: &LampRules<'_>,
) -> bool {
	!lamp.is_street_light || rules.street_lights_are_on
}

#[cfg(test)]
mod tests {
	use super::*;

	fn lamp(
		kind: LampKind,
		place: (i32, i32),
	) -> LampFact {
		LampFact {
			place,
			kind,
			colour: [255, 100, 80],
			radius: 6,
			is_street_light: false,
			is_on: true,
			room: Some(7),
			has_grid_power: true,
		}
	}

	fn rules(listed: &SwitchStates) -> LampRules<'_> {
		LampRules {
			listed,
			unlisted_rooms_are_dark: false,
			seed_text: "pzr",
			street_lights_are_on: false,
		}
	}

	#[test]
	fn ls_s5_a_seen_lamp_with_power_is_a_source() {
		let none = SwitchStates::new();
		let made = lamp_light(&[lamp(LampKind::Lamp, (3, 4))], 0, &rules(&none), &|_, _| true);
		assert_eq!(made.switched.len(), 1);
		assert_eq!(made.switched[0].place, (3, 4));
	}

	#[test]
	fn li15_a_lamp_on_a_square_the_player_has_not_seen_gives_no_light() {
		let none = SwitchStates::new();
		let made = lamp_light(&[lamp(LampKind::Lamp, (3, 4))], 0, &rules(&none), &|_, _| false);
		assert!(made.switched.is_empty());
	}

	#[test]
	fn ls_s5_a_lamp_with_no_building_near_is_dark() {
		let none = SwitchStates::new();
		let post = LampFact {
			has_grid_power: false,
			..lamp(LampKind::Lamp, (3, 4))
		};
		assert!(lamp_light(&[post], 0, &rules(&none), &|_, _| true).switched.is_empty());
	}

	#[test]
	fn the_scene_lists_a_state_and_it_wins() {
		let mut listed = SwitchStates::new();
		listed.insert((3, 4, 0), false);
		let made = lamp_light(&[lamp(LampKind::Lamp, (3, 4))], 0, &rules(&listed), &|_, _| true);
		assert!(made.switched.is_empty());
		listed.insert((5, 5, 0), true);
		let switch =
			lamp_light(&[lamp(LampKind::RoomSwitch, (5, 5))], 0, &rules(&listed), &|_, _| true);
		assert!(switch.lit_rooms.contains(&7));
	}

	#[test]
	fn ls_s7_a_street_light_shines_at_night_only() {
		let none = SwitchStates::new();
		let street = LampFact {
			is_street_light: true,
			..lamp(LampKind::Lamp, (3, 4))
		};
		assert!(
			lamp_light(std::slice::from_ref(&street), 0, &rules(&none), &|_, _| true).switched.is_empty()
		);
		let night = LampRules {
			street_lights_are_on: true,
			..rules(&none)
		};
		assert_eq!(lamp_light(&[street], 0, &night, &|_, _| true).switched.len(), 1);
	}

	#[test]
	fn ls_s1_about_a_quarter_of_the_rooms_start_lit_and_the_same_ones_every_time() {
		let lit = (0..4_000).filter(|room| room_starts_lit("pzr", *room)).count();
		assert!((850..1_150).contains(&lit), "{lit} of 4000");
		assert_eq!(room_starts_lit("pzr", 12), room_starts_lit("pzr", 12));
	}
}
