//! A golden square listing (a `vis` row of the screenshot oracle's `mod_output.jsonl`) as a flat world.
//!
//! A row lists the squares of a 29 by 29 box round the player: `[x, y, z, flags, r, g, b, objects]`, where flag 1 means the square
//! exists, 2 the game's can-see and 4 its could-see flag, and `objects` is `|`-separated `sprite:alpha:alpha` with
//! `#op=0/1` after an object that has an open state.

use std::collections::HashMap;

use pz_world::fake::FlatObject;
use pz_world::{FlatWorld, ObjectKind, SquareArea, SquarePos, TileCatalog};
use serde_json::Value;

use crate::tiles::{SPRITELESS_CURTAIN, SpriteDef};

const EXISTS_FLAG: i64 = 1;

/// One square of a listing.
pub struct ListedSquare {
	pub pos: SquarePos,
	flags: i64,
	pub objects: String,
	/// The light of the square: the mean of the listed red, green and blue.
	pub brightness: f64,
}

impl ListedSquare {
	pub fn exists(&self) -> bool {
		self.flags & EXISTS_FLAG != 0
	}
}

/// The squares of a `vis` row.
pub fn listed_squares(row: &Value) -> Vec<ListedSquare> {
	row["squares"]
		.as_array()
		.map(|rows| {
			rows.iter()
				.map(|s| ListedSquare {
					pos: SquarePos::new(
						s[0].as_i64().unwrap_or(0) as i32,
						s[1].as_i64().unwrap_or(0) as i32,
						s[2].as_i64().unwrap_or(0) as i32,
					),
					flags: s[3].as_i64().unwrap_or(0),
					objects: s[7].as_str().unwrap_or_default().to_owned(),
					brightness: (s[4].as_f64().unwrap_or(0.0)
						+ s[5].as_f64().unwrap_or(0.0)
						+ s[6].as_f64().unwrap_or(0.0))
						/ 3.0,
				})
				.collect()
		})
		.unwrap_or_default()
}

/// The area that holds the listed squares.
pub fn area_of(squares: &[ListedSquare]) -> SquareArea {
	let low = (
		squares.iter().map(|s| s.pos.x).min().unwrap_or(0),
		squares.iter().map(|s| s.pos.y).min().unwrap_or(0),
	);
	let high = (
		squares.iter().map(|s| s.pos.x).max().unwrap_or(0) + 1,
		squares.iter().map(|s| s.pos.y).max().unwrap_or(0) + 1,
	);
	SquareArea::new(low, high)
}

/// The objects of a square: the sprite names (with the state variant the listing says) and their kinds.
fn objects_of(
	listed: &str,
	kinds: &HashMap<String, ObjectKind>,
) -> Vec<FlatObject> {
	listed
		.split('|')
		.filter(|entry| !entry.is_empty())
		.map(|entry| {
			let (head, state) = entry.split_once('#').unwrap_or((entry, ""));
			let name = head.split(':').next().unwrap_or_default();
			let open = state
				.split(';')
				.find_map(|pair| pair.strip_prefix("op="))
				.map(|value| value == "1");
			let kind = kinds.get(name).copied().unwrap_or(ObjectKind::Plain);
			let stateful = matches!(kind, ObjectKind::Door | ObjectKind::Curtain)
				|| name == SPRITELESS_CURTAIN;
			match open {
				Some(open) if stateful => {
					let variant = SpriteDef::variant_name(name, open);
					let variant_kind = kinds.get(&variant).copied().unwrap_or(ObjectKind::Plain);
					FlatObject::of_kind(&variant, variant_kind)
				}
				_ => FlatObject::of_kind(name, kind),
			}
		})
		.collect()
}

/// A flat world of the squares that exist in a listing.
pub fn build_world(
	catalog: &TileCatalog,
	kinds: &HashMap<String, ObjectKind>,
	squares: &[ListedSquare],
) -> FlatWorld {
	let mut world = FlatWorld::new(catalog.clone());
	for square in squares.iter().filter(|square| square.exists()) {
		world = world.with_square(square.pos, &objects_of(&square.objects, kinds));
	}
	world
}

/// Whether the listing puts a room on the square at `pos`: its `cuts` rows carry a room id text for squares inside a room and
/// the number -1 for the others.
pub fn square_is_in_room(
	row: &Value,
	pos: SquarePos,
) -> bool {
	row["cuts"].as_array().is_some_and(|cuts| {
		cuts.iter().any(|cut| {
			cut[0].as_i64() == Some(i64::from(pos.x))
				&& cut[1].as_i64() == Some(i64::from(pos.y))
				&& cut[2].as_i64() == Some(i64::from(pos.z))
				&& cut[4].is_string()
		})
	})
}
