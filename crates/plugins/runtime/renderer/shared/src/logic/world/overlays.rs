//! Tile overlays: the sprites an object gets from the overlay tables by a hash of its square's coordinates (spec
//! `spec/render/overlays.md` V3 to V6, ledger `render.overlays.tile.001`).
//!
//! The tables are the install's `media/lua/server/Items/*Overlays*.lua`: one line per sprite, `overlayMap["sprite"] = {{ name = ...,
//! chance = ..., usage = "...", tiles = {...} }}`. They are data read at run time.

use std::collections::HashMap;
use std::path::Path;

const TABLE_FOLDER: &str = "media/lua/server/Items";
const TABLE_FILE_MARK: &str = "Overlays";
const ROW_START: &str = "overlayMap[\"";
/// V3: the entries the stock uses name this room, which every square matches.
const ANY_ROOM: &str = "other";
const NO_TILE: &str = "none";
const TABLETOP_USAGE: &str = "tabletop";

/// One entry of a sprite's overlay table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayEntry {
	pub room: String,
	pub chance: u32,
	pub usage: String,
	/// The tile names; `None` is the entry's "no overlay" tile.
	pub tiles: Vec<Option<String>>,
}

/// The overlay tables, by the sprite they belong to.
#[derive(Debug, Clone, Default)]
pub struct OverlayTables {
	by_sprite: HashMap<String, Vec<OverlayEntry>>,
}

impl OverlayTables {
	/// Reads every overlay table file of an install; none are found when the folder is missing.
	pub fn open(install: &Path) -> OverlayTables {
		let mut tables = OverlayTables::default();
		let Ok(files) = std::fs::read_dir(install.join(TABLE_FOLDER)) else {
			return tables;
		};
		let mut paths: Vec<_> = files
			.filter_map(Result::ok)
			.map(|f| f.path())
			.filter(|p| {
				p.file_name()
					.and_then(|n| n.to_str())
					.is_some_and(|n| n.contains(TABLE_FILE_MARK) && n.ends_with(".lua"))
			})
			.collect();
		paths.sort();
		for path in paths {
			let text = std::fs::read(&path)
				.map(|b| String::from_utf8_lossy(&b).into_owned())
				.unwrap_or_default();
			tables.read_text(&text);
		}
		tables
	}

	/// Reads the rows of one table file's text.
	pub fn read_text(
		&mut self,
		text: &str,
	) {
		for line in text.lines() {
			if let Some((sprite, entries)) = read_row(line.trim()) {
				self.by_sprite.insert(sprite, entries);
			}
		}
	}

	pub fn entries_of(
		&self,
		sprite: &str,
	) -> Option<&[OverlayEntry]> {
		self.by_sprite.get(sprite).map(Vec::as_slice)
	}

	/// V4: the overlay sprite the tables give the object at (x, y, z), `None` for no overlay. `covered`: a later object of the square is a
	/// table or table top (V5).
	pub fn overlay_for(
		&self,
		sprite: &str,
		(x, y, z): (i32, i32, i32),
		covered: bool,
	) -> Option<&str> {
		let entries = self.entries_of(sprite)?;
		let candidates: Vec<&OverlayEntry> = entries
			.iter()
			.filter(|e| e.room.eq_ignore_ascii_case(ANY_ROOM) && usage_allows(&e.usage, z))
			.collect();
		if candidates.is_empty() {
			return None;
		}
		let mut generator = LocationGenerator::seeded(i64::from(x), i64::from(y), i64::from(z));
		let entry = candidates[generator.below(candidates.len() as u32) as usize];
		if entry.usage.contains(TABLETOP_USAGE) && covered {
			return None;
		}
		let mut generator =
			LocationGenerator::seeded(i64::from(x.abs()), i64::from(y.abs()), i64::from(z.abs()));
		if entry.chance == 0 || generator.below(entry.chance) != 0 || entry.tiles.is_empty() {
			return None;
		}
		entry.tiles[generator.below(entry.tiles.len() as u32) as usize].as_deref()
	}
}

/// One row: the sprite and its entries.
fn read_row(line: &str) -> Option<(String, Vec<OverlayEntry>)> {
	let rest = line.strip_prefix(ROW_START)?;
	let (sprite, rest) = rest.split_once("\"]")?;
	let mut entries = Vec::new();
	let mut tail = rest;
	while let Some(at) = tail.find("name") {
		tail = &tail[at..];
		let (entry, after) = read_entry(tail)?;
		entries.push(entry);
		tail = after;
	}
	Some((sprite.to_owned(), entries))
}

/// One `name = "...", chance = n, usage = "...", tiles = {...}` group.
fn read_entry(text: &str) -> Option<(OverlayEntry, &str)> {
	let (room, rest) = quoted_after(text, "name")?;
	let (chance, rest) = number_after(rest, "chance")?;
	let (usage, rest) = quoted_after(rest, "usage")?;
	let at = rest.find("tiles")?;
	let rest = &rest[at..];
	let open = rest.find('{')?;
	let close = rest[open..].find('}')? + open;
	let tiles = rest[open + 1..close]
		.split(',')
		.map(|t| t.trim().trim_matches('"'))
		.filter(|t| !t.is_empty())
		.map(|t| (!t.eq_ignore_ascii_case(NO_TILE)).then(|| t.to_owned()))
		.collect();
	Some((
		OverlayEntry {
			room,
			chance,
			usage,
			tiles,
		},
		&rest[close..],
	))
}

fn quoted_after<'a>(
	text: &'a str,
	key: &str,
) -> Option<(String, &'a str)> {
	let rest = &text[text.find(key)? + key.len()..];
	let open = rest.find('"')? + 1;
	let close = rest[open..].find('"')? + open;
	Some((rest[open..close].to_owned(), &rest[close + 1..]))
}

fn number_after<'a>(
	text: &'a str,
	key: &str,
) -> Option<(u32, &'a str)> {
	let rest = &text[text.find(key)? + key.len()..];
	let rest = rest.trim_start().strip_prefix('=')?.trim_start();
	let end = rest.find(|c: char| !c.is_ascii_digit())?;
	Some((rest[..end].parse().ok()?, &rest[end..]))
}

/// V3: a `usage` of `z=n` allows only level n, `z>n` the levels above n; the other words (`tabletop`, `alpha=a`) allow every level.
fn usage_allows(
	usage: &str,
	level: i32,
) -> bool {
	usage.split(';').filter(|p| !p.is_empty()).all(|part| {
		if let Some(n) = part.strip_prefix("z=") {
			n.parse::<i32>().is_ok_and(|n| n == level)
		} else if let Some(n) = part.strip_prefix("z>") {
			n.parse::<i32>().is_ok_and(|n| level > n)
		} else {
			true
		}
	})
}

/// V4: the generator seeded with a square's coordinates: SplitMix64 fills the two words of xoroshiro128+.
struct LocationGenerator {
	s0: u64,
	s1: u64,
}

const SPLITMIX_INCREMENT: u64 = 0x9E37_79B9_7F4A_7C15;
const SPLITMIX_FIRST_MULTIPLIER: u64 = 0xBF58_476D_1CE4_E5B9;
const SPLITMIX_SECOND_MULTIPLIER: u64 = 0x94D0_49BB_1331_11EB;

impl LocationGenerator {
	fn seeded(
		x: i64,
		y: i64,
		z: i64,
	) -> LocationGenerator {
		let mut state = ((z << 16) | (y << 32) | x) as u64;
		let mut split = || {
			state = state.wrapping_add(SPLITMIX_INCREMENT);
			let mut mixed = state;
			mixed = (mixed ^ (mixed >> 30)).wrapping_mul(SPLITMIX_FIRST_MULTIPLIER);
			mixed = (mixed ^ (mixed >> 27)).wrapping_mul(SPLITMIX_SECOND_MULTIPLIER);
			mixed ^ (mixed >> 31)
		};
		let (s0, s1) = (split(), split());
		LocationGenerator {
			s0,
			s1,
		}
	}

	fn next_32_bits(&mut self) -> u32 {
		let result = self.s0.wrapping_add(self.s1);
		let mixed = self.s1 ^ self.s0;
		self.s0 = self.s0.rotate_left(55) ^ mixed ^ (mixed << 14);
		self.s1 = mixed.rotate_left(36);
		result as u32
	}

	/// A whole number below `bound`: the high 31 bits scaled.
	fn below(
		&mut self,
		bound: u32,
	) -> u32 {
		((u64::from(self.next_32_bits() >> 1) * u64::from(bound)) >> 31) as u32
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const ROW: &str = r#"overlayMap["fixtures_counters_01_1"] = {{ name = "other", chance = 4, usage = "", tiles = {"fixtures_overlay_counters_01_1", "none"} }, { name = "kitchen", chance = 2, usage = "z=0;tabletop", tiles = {"a"} }}"#;

	#[test]
	fn a_row_gives_its_entries_with_none_as_no_tile() {
		let (sprite, entries) = read_row(ROW).expect("a row");
		assert_eq!(sprite, "fixtures_counters_01_1");
		assert_eq!(entries.len(), 2);
		assert_eq!(entries[0].chance, 4);
		assert_eq!(entries[0].tiles, [Some("fixtures_overlay_counters_01_1".to_owned()), None]);
		assert_eq!(entries[1].room, "kitchen");
		assert_eq!(entries[1].usage, "z=0;tabletop");
	}

	#[test]
	fn usage_words_limit_the_levels() {
		assert!(usage_allows("", 3));
		assert!(usage_allows("tabletop", 0));
		assert!(usage_allows("z=0", 0) && !usage_allows("z=0", 1));
		assert!(usage_allows("z>0", 1) && !usage_allows("z>0", 0));
	}

	#[test]
	fn the_generator_gives_values_below_the_bound_and_is_repeatable() {
		let mut a = LocationGenerator::seeded(10695, 9382, 0);
		let mut b = LocationGenerator::seeded(10695, 9382, 0);
		for bound in [1, 2, 4, 7] {
			let value = a.below(bound);
			assert!(value < bound);
			assert_eq!(value, b.below(bound));
		}
	}
}
