//! The probe loop: reads the input file line by line and answers each request.

use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::PathBuf;

use pz_data::script::script_sources;
use pz_data::tiles::{
	OBJECT_TYPES, SpriteTable, load_sprite_table, read_entity_sprites, stock_tile_files,
};
use pz_erosion::calendar::{GameDate, SeasonCalendar};
use pz_erosion::clock::{ClockSettings, ErosionClock};
use pz_erosion::decision::{SquareInput, SquareNumbers};
use pz_erosion::draw_table::DEFAULT_TABLE_PATH;
use pz_erosion::plant_pictures::{ErosionSwitches, PlantPictures};
use pz_erosion::position::{ErosionTables, magic_number};
use pz_erosion::season::{Season, SeasonOnDate};
use pz_erosion::square::{ErosionEnv, SquareErosion};
use pz_probe_kit::json;
use pz_probe_kit::options::ProbeOptions;
use serde_json::Value;

use crate::lines;

const INPUT_FLAG: &str = "--input";
const DRAW_TABLE_FLAG: &str = "--draw-table";
/// The harness runs the faithful profile (docs/design/engine-settings.md).
const SWITCHES: ErosionSwitches = ErosionSwitches::FAITHFUL;
/// Steps the clock probe takes after the start (two game days of ten-minute steps).
const CLOCK_PROBE_STEPS: (usize, usize) = (1, 288);

pub fn run(options: &ProbeOptions) -> Result<(), String> {
	let input = options
		.extra
		.get(INPUT_FLAG)
		.ok_or("--input FILE is needed")?;
	let draw_path = options
		.extra
		.get(DRAW_TABLE_FLAG)
		.map(PathBuf::from)
		.unwrap_or_else(|| pz_probe_kit::config::repo_root().join(DEFAULT_TABLE_PATH));
	let tables = ErosionTables::load(&draw_path).map_err(|error| error.to_string())?;
	let walls = WallSprites::read(options)?;
	let reader = BufReader::new(std::fs::File::open(input).map_err(|e| format!("{input}: {e}"))?);
	if let Some(folder) = options.output.parent() {
		std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
	}
	let file = std::fs::File::create(&options.output)
		.map_err(|e| format!("{}: {e}", options.output.display()))?;
	let mut out = BufWriter::new(file);
	let mut probe = Probe {
		tables: &tables,
		walls,
		case: Case::default(),
	};
	for (number, line) in reader.lines().enumerate() {
		let line = line.map_err(|e| format!("{input}: {e}"))?;
		if line.trim().is_empty() {
			continue;
		}
		let value: Value =
			serde_json::from_str(&line).map_err(|e| format!("{input} line {}: {e}", number + 1))?;
		for answer in probe.answer(&value)? {
			writeln!(out, "{answer}").map_err(|e| e.to_string())?;
		}
	}
	out.flush().map_err(|e| e.to_string())
}

/// Which sprites have the wall object type (R12), read from the install's tile definitions.
struct WallSprites {
	table: SpriteTable,
	wall_type: usize,
}

impl WallSprites {
	fn read(options: &ProbeOptions) -> Result<WallSprites, String> {
		let entities = read_entity_sprites(&script_sources(&options.install, &[]))
			.map_err(|e| e.to_string())?;
		let table = load_sprite_table(&stock_tile_files(&options.install), &[], &entities);
		let wall_type = OBJECT_TYPES
			.iter()
			.position(|name| *name == "wall")
			.ok_or("the object types have no wall")?;
		Ok(WallSprites { table, wall_type })
	}

	fn holds_wall(&self, objects: &[String]) -> bool {
		objects.iter().any(|name| {
			self.table
				.sprites
				.get(name)
				.is_some_and(|sprite| sprite.object_type == Some(self.wall_type))
		})
	}
}

/// The state of the case being read: the clock and date of its header and a fresh plant picture cycle.
struct Case {
	clock: i32,
	date: SeasonOnDate,
	plants: PlantPictures,
	name: String,
}

impl Default for Case {
	fn default() -> Self {
		Case {
			clock: 0,
			date: SeasonOnDate {
				season: Season::Summer,
				day: 0,
				length: 1,
			},
			plants: PlantPictures::new(SWITCHES),
			name: String::new(),
		}
	}
}

struct Probe<'a> {
	tables: &'a ErosionTables,
	walls: WallSprites,
	case: Case,
}

impl Probe<'_> {
	fn answer(&mut self, value: &Value) -> Result<Vec<String>, String> {
		match value["kind"].as_str() {
			Some("case") => self.start_case(value),
			Some("chunk") => self.chunk(value),
			Some("calendar") => self.calendar(value),
			Some("clock") => self.clock(value),
			other => Err(format!("unknown input line kind {other:?}")),
		}
	}

	fn start_case(&mut self, value: &Value) -> Result<Vec<String>, String> {
		let season = whole(value, "season")?;
		self.case = Case {
			clock: whole(value, "etick")? as i32,
			date: SeasonOnDate {
				season: Season::from_id(season).ok_or(format!("season id {season}"))?,
				day: whole(value, "day")? as i32,
				length: whole(value, "days")? as i32,
			},
			plants: PlantPictures::new(SWITCHES),
			name: value["case"].as_str().unwrap_or_default().to_owned(),
		};
		Ok(Vec::new())
	}

	fn chunk(&mut self, value: &Value) -> Result<Vec<String>, String> {
		let (chunk_x, chunk_y) = (whole(value, "cx")? as i32, whole(value, "cy")? as i32);
		let soil = self.tables.chunk_soil(chunk_x, chunk_y);
		let mut answers = vec![lines::object(vec![
			("kind", json::string("chunk")),
			("case", json::string(&self.case.name)),
			("cx", chunk_x.to_string()),
			("cy", chunk_y.to_string()),
			("soil", soil.class.to_string()),
			("moisture", lines::float(soil.moisture)),
			("minerals", lines::float(soil.minerals)),
		])];
		for square in value["squares"].as_array().into_iter().flatten() {
			answers.push(self.square(square)?);
		}
		Ok(answers)
	}

	fn square(&mut self, value: &Value) -> Result<String, String> {
		let (x, y) = (whole(value, "x")? as i32, whole(value, "y")? as i32);
		let noise = self.tables.square_noise(x, y);
		let draw = self.tables.draw_number(x, y);
		let own_soil = self.tables.soil_class_at(x, y);
		let mut fields = vec![
			("kind", json::string("square")),
			("case", json::string(&self.case.name)),
			("x", x.to_string()),
			("y", y.to_string()),
			("e", noise.value.to_string()),
			("noise", lines::float(noise.float)),
			("soil", own_soil.to_string()),
			("magic", lines::float(magic_number(draw))),
			("r", draw.to_string()),
		];
		if let Some(before) = value["pre"].as_array() {
			fields.extend(self.step(value, before, x, y)?);
		}
		Ok(lines::object(fields))
	}

	/// The square step with the numbers the input gives (check C): records, objects and attached pictures.
	fn step(
		&mut self,
		value: &Value,
		before: &[Value],
		x: i32,
		y: i32,
	) -> Result<Vec<(&'static str, String)>, String> {
		let objects: Vec<String> = before
			.iter()
			.map(|name| name.as_str().unwrap_or_default().to_owned())
			.collect();
		let input = SquareInput {
			x,
			y,
			holds_wall: self.walls.holds_wall(&objects),
			exterior: whole(value, "ext")? != 0,
			objects: &objects,
		};
		let numbers = SquareNumbers {
			noise_value: whole(value, "e")? as i32,
			soil: whole(value, "soil")? as u8,
			draw: whole(value, "r")? as u8,
		};
		let env = ErosionEnv {
			tables: self.tables,
			clock: self.case.clock,
			date: self.case.date,
		};
		let eroded = SquareErosion::first_visit(&env, &mut self.case.plants, &input, &numbers);
		let records: Vec<String> = eroded.record.iter().map(lines::record).collect();
		let texts: Vec<String> = eroded.objects.iter().map(lines::object_text).collect();
		let attached: Vec<String> = eroded
			.objects
			.iter()
			.map(|object| lines::strings(&lines::attached(object)))
			.collect();
		Ok(vec![
			("records", json::array(&records)),
			("objects", lines::strings(&texts)),
			("attached", json::array(&attached)),
		])
	}

	fn calendar(&self, value: &Value) -> Result<Vec<String>, String> {
		let setting = whole(value, "temperature")? as u8;
		let (first, last) = (whole(value, "first")? as i32, whole(value, "last")? as i32);
		let calendar = SeasonCalendar::new(&self.tables.spec.season_noise, setting);
		Ok((first..=last)
			.map(|year| calendar_year_line(&calendar, setting, year))
			.collect())
	}

	fn clock(&self, value: &Value) -> Result<Vec<String>, String> {
		let settings = ClockSettings {
			months_since_apocalypse: whole(value, "TimeSinceApo")? as i32,
			speed: whole(value, "ErosionSpeed")? as u8,
			erosion_days: whole(value, "ErosionDays")? as i32,
		};
		let mut clock = ErosionClock::start(settings);
		let start = clock.value();
		let mut reads = [0, 0];
		let mut steps_taken = 0;
		for (read, steps) in reads
			.iter_mut()
			.zip([CLOCK_PROBE_STEPS.0, CLOCK_PROBE_STEPS.1])
		{
			while steps_taken < steps {
				clock.advance();
				steps_taken += 1;
			}
			*read = clock.value();
		}
		Ok(vec![lines::object(vec![
			("kind", json::string("clock")),
			(
				"combo",
				json::string(value["combo"].as_str().unwrap_or_default()),
			),
			("start", start.to_string()),
			("after1", reads[0].to_string()),
			("after288", reads[1].to_string()),
		])])
	}
}

/// One `calendar` line: the season id, season day and season length of every date of the year from 1 January.
fn calendar_year_line(calendar: &SeasonCalendar<'_>, setting: u8, year: i32) -> String {
	let dates = dates_of_year(year);
	let seasons: Vec<SeasonOnDate> = dates.iter().map(|&date| calendar.season_on(date)).collect();
	lines::object(vec![
		("kind", json::string("calendar")),
		("temperature", setting.to_string()),
		("year", year.to_string()),
		(
			"season",
			lines::numbers(seasons.iter().map(|s| s.season.id())),
		),
		("day", lines::numbers(seasons.iter().map(|s| s.day))),
		("length", lines::numbers(seasons.iter().map(|s| s.length))),
	])
}

/// Every date of the year as the game's date (month 0 to 11, day from 1).
fn dates_of_year(year: i32) -> Vec<GameDate> {
	let mut dates = Vec::new();
	for month in 0..12u32 {
		for day in 1..=days_in_month(year, month) {
			dates.push(GameDate { year, month, day });
		}
	}
	dates
}

fn days_in_month(year: i32, month: u32) -> i32 {
	const DAYS: [i32; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
	let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
	DAYS[month as usize] + i32::from(month == 1 && leap)
}

/// A whole number field of an input line.
fn whole(value: &Value, key: &str) -> Result<i64, String> {
	value[key]
		.as_i64()
		.ok_or_else(|| format!("input line has no whole number {key:?}: {value}"))
}
