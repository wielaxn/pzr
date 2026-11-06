//! The census lines in the oracle's format (`tests/oracle/zombies/zrun.py`, `census_lua`): `chunk` and `z` lines of a set, and the
//! `census` events with the world age.

use std::path::Path;

use pz_probe_kit::dump;
use pz_probe_kit::ordered::Json;

/// Everything one replay wrote.
#[derive(Default)]
pub struct Written {
	pub lines: Vec<String>,
	pub events: Vec<String>,
	pub censuses: Vec<String>,
}

/// What the oracle's zombies of a census stand on, by the engine's reading of the ground (spec P7, P12).
pub struct GroundCheck {
	pub tag: String,
	pub outdoor: usize,
	pub outdoor_on_open_square: usize,
	pub outdoor_beside_wall: usize,
	pub sitters: usize,
	pub sitters_beside_wall: usize,
	pub open_squares: usize,
	pub open_squares_with_wall_in_reach: usize,
}

/// One zombie of a census.
pub struct ZombieRow {
	pub id: u64,
	pub x: f64,
	pub y: f64,
	pub level: i32,
	pub outfit: String,
	pub female: bool,
	pub sitting: bool,
	pub speed_type: i64,
	pub health: f64,
	pub in_room: bool,
}

/// A census to write.
pub struct CensusRows<'a> {
	pub set: &'a str,
	pub tag: &'a str,
	pub age: f64,
	pub player: (f64, f64),
	pub chunks: Vec<((i32, i32), u8)>,
	pub zombies: Vec<ZombieRow>,
}

impl Written {
	/// Adds a census.
	/// Adds a line of the ground check.
	pub fn add_ground_check(&mut self, check: &GroundCheck) {
		self.events.push(
			Json::object([
				("kind", Json::text("ground_check")),
				("tag", Json::text(&check.tag)),
				("outdoor", Json::Int(check.outdoor as i64)),
				(
					"outdoor_on_open_square",
					Json::Int(check.outdoor_on_open_square as i64),
				),
				(
					"outdoor_beside_wall",
					Json::Int(check.outdoor_beside_wall as i64),
				),
				("sitters", Json::Int(check.sitters as i64)),
				(
					"sitters_beside_wall",
					Json::Int(check.sitters_beside_wall as i64),
				),
				("open_squares", Json::Int(check.open_squares as i64)),
				(
					"open_squares_with_wall_in_reach",
					Json::Int(check.open_squares_with_wall_in_reach as i64),
				),
			])
			.line(),
		);
	}

	/// Adds a census.
	pub fn add(&mut self, rows: &CensusRows<'_>) {
		let common = |kind: &str| {
			vec![
				("set".to_owned(), Json::text(rows.set)),
				("t".to_owned(), Json::text(kind)),
			]
		};
		let place = vec![
			("ts".to_owned(), Json::Float(rows.age)),
			("bx".to_owned(), Json::Float(round1(rows.player.0))),
			("by".to_owned(), Json::Float(round1(rows.player.1))),
		];
		for &((cx, cy), intensity) in &rows.chunks {
			let mut fields = common("chunk");
			fields.extend([
				("cx".to_owned(), Json::Int(i64::from(cx))),
				("cy".to_owned(), Json::Int(i64::from(cy))),
				("int".to_owned(), Json::Int(i64::from(intensity))),
			]);
			fields.extend(place.clone());
			self.lines.push(Json::object(fields).line());
		}
		for zombie in &rows.zombies {
			let mut fields = common("z");
			fields.extend(zombie_fields(zombie));
			fields.extend(place.clone());
			self.lines.push(Json::object(fields).line());
		}
		self.events.push(
			Json::object([
				("kind", Json::text("census")),
				("tag", Json::text(rows.tag)),
				("zombies", Json::Int(rows.zombies.len() as i64)),
				("chunks", Json::Int(rows.chunks.len() as i64)),
				(
					"age",
					Json::object([("age", Json::Float(rows.age)), ("mpd", Json::Float(90.0))]),
				),
			])
			.line(),
		);
		self.censuses.push(rows.tag.to_owned());
	}
}

fn zombie_fields(zombie: &ZombieRow) -> Vec<(String, Json)> {
	let flag = |name: &str, value: bool| (name.to_owned(), Json::Bool(value));
	vec![
		("id".to_owned(), Json::Int(zombie.id as i64)),
		("x".to_owned(), Json::Float(zombie.x)),
		("y".to_owned(), Json::Float(zombie.y)),
		("z".to_owned(), Json::Float(f64::from(zombie.level))),
		("out".to_owned(), Json::text(&zombie.outfit)),
		flag("crawl", false),
		flag("fake", false),
		flag("sit", zombie.sitting),
		flag("skel", false),
		flag("fem", zombie.female),
		("speed".to_owned(), Json::Int(zombie.speed_type)),
		("hp".to_owned(), Json::Float(zombie.health)),
		flag("room", zombie.in_room),
		flag("outside", !zombie.in_room),
		("zone".to_owned(), Json::text("")),
	]
}

fn round1(value: f64) -> f64 {
	(value * 10.0).round() / 10.0
}

/// Writes `lines.jsonl` and `events.jsonl` of a run into its folder.
pub fn write(folder: &Path, written: &Written) -> Result<(), String> {
	dump::write_lines(
		&folder.join("lines.jsonl"),
		written.lines.iter().map(String::as_str),
	)?;
	dump::write_lines(
		&folder.join("events.jsonl"),
		written.events.iter().map(String::as_str),
	)
}
