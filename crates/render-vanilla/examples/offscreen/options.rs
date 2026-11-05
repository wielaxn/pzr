//! The command line of the offscreen example.

use std::path::{Path, PathBuf};

use pz_render_shared::world::{ErosionSetup, StartDate};
use pz_render_vanilla::AdapterPreference;

const CONFIG_FILE: &str = ".local/config.toml";
const DEFAULT_SIZE: (u32, u32) = (1280, 720);
const SCENES_FOLDER: &str = "tools/oracle/screen_scenes";
const RENDERS_FOLDER: &str = ".local/renders";

/// What the command line asked for.
pub struct Options {
	pub scenes: Vec<PathBuf>,
	pub out: PathBuf,
	pub size: (u32, u32),
	pub install: PathBuf,
	pub adapter: AdapterPreference,
	pub run_id: String,
	pub only: Option<String>,
	/// Pixels whose covering sprites are listed on stderr (`--probe X,Y`, repeatable).
	pub probes: Vec<(u32, u32)>,
	/// A folder that gets `<shot>.tsv` with one line per near depth tie between two tiles (`--ties DIR`).
	pub ties: Option<PathBuf>,
	/// The draw table, start date and erosion clock of the world (`--draw-table`, `--start-date`, `--erosion-clock`).
	pub erosion: ErosionSetup,
	pub command_line: Vec<String>,
}

impl Options {
	pub fn parse(args: &[String]) -> Result<Options, String> {
		let mut scenes = Vec::new();
		let mut out = None;
		let mut size = DEFAULT_SIZE;
		let mut install = None;
		let mut adapter = AdapterPreference::Automatic;
		let mut run_id = None;
		let mut only = None;
		let mut probes = Vec::new();
		let mut ties = None;
		let mut erosion = ErosionSetup::default_in(&repo_root());
		let mut rest = args.iter();
		while let Some(flag) = rest.next() {
			if flag == "--software" {
				adapter = AdapterPreference::SoftwareOnly;
				continue;
			}
			let value = rest.next().ok_or(format!("{flag} needs a value"))?;
			match flag.as_str() {
				"--scene" => scenes.push(scene_path(value)),
				"--scene-list" => scenes.extend(scene_list(value)?),
				"--out" => out = Some(PathBuf::from(value)),
				"--size" => size = parse_size(value)?,
				"--install" => install = Some(PathBuf::from(value)),
				"--run-id" => run_id = Some(value.clone()),
				"--only" => only = Some(value.clone()),
				"--probe" => probes.push(parse_pixel(value)?),
				"--ties" => ties = Some(PathBuf::from(value)),
				"--draw-table" => erosion.draw_table = PathBuf::from(value),
				"--start-date" => erosion.start = parse_start_date(value)?,
				"--erosion-clock" => {
					erosion.clock = value.parse().map_err(|_| format!("bad clock {value:?}"))?;
				}
				other => return Err(format!("unknown option {other}")),
			}
		}
		let run_id = run_id.unwrap_or_else(default_run_id);
		Ok(Options {
			scenes,
			out: out.unwrap_or_else(|| repo_root().join(RENDERS_FOLDER).join(&run_id)),
			size,
			install: match install {
				Some(path) => path,
				None => oracle_install()?,
			},
			adapter,
			run_id,
			only,
			probes,
			ties,
			erosion,
			command_line: args.to_vec(),
		})
	}

	/// Whether a shot passes the `--only` filter.
	pub fn wants(&self, shot_name: &str) -> bool {
		self.only
			.as_ref()
			.is_none_or(|text| shot_name.contains(text.as_str()))
	}
}

/// A bare name is a file of the committed scene folder; anything else is a path.
fn scene_path(value: &str) -> PathBuf {
	if value.contains('/') || value.ends_with(".json") {
		return PathBuf::from(value);
	}
	repo_root()
		.join(SCENES_FOLDER)
		.join(format!("{value}.json"))
}

/// A text file with one scene name or path per line; blank lines and lines starting with `#` are skipped.
fn scene_list(path: &str) -> Result<Vec<PathBuf>, String> {
	let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
	Ok(text
		.lines()
		.map(str::trim)
		.filter(|line| !line.is_empty() && !line.starts_with('#'))
		.map(scene_path)
		.collect())
}

fn parse_size(text: &str) -> Result<(u32, u32), String> {
	let (width, height) = text.split_once('x').ok_or("--size is WIDTHxHEIGHT")?;
	let number = |t: &str| t.parse::<u32>().map_err(|_| format!("bad size {text:?}"));
	Ok((number(width)?, number(height)?))
}

/// `MONTH-DAY` (the start of a world in 1993) or `YEAR-MONTH-DAY`, month 1 to 12.
fn parse_start_date(text: &str) -> Result<StartDate, String> {
	let bad = || format!("--start-date is MONTH-DAY or YEAR-MONTH-DAY, not {text:?}");
	let numbers: Vec<i32> = text
		.split('-')
		.map(|part| part.parse::<i32>().map_err(|_| bad()))
		.collect::<Result<_, _>>()?;
	let (year, month, day) = match numbers[..] {
		[month, day] => (StartDate::default().year, month, day),
		[year, month, day] => (year, month, day),
		_ => return Err(bad()),
	};
	if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
		return Err(bad());
	}
	Ok(StartDate {
		year,
		month: month as u32,
		day: day as u32,
	})
}

fn parse_pixel(text: &str) -> Result<(u32, u32), String> {
	let (x, y) = text.split_once(',').ok_or("--probe is X,Y")?;
	let number = |t: &str| t.parse::<u32>().map_err(|_| format!("bad pixel {text:?}"));
	Ok((number(x)?, number(y)?))
}

fn default_run_id() -> String {
	let seconds = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map_or(0, |d| d.as_secs());
	format!("offscreen-{seconds}")
}

/// The repository root: two levels above this crate's manifest.
pub fn repo_root() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The `oracle` path of the `[install]` table of `.local/config.toml` (simple `key = "value"` lines only).
fn oracle_install() -> Result<PathBuf, String> {
	let path = repo_root().join(CONFIG_FILE);
	let text = std::fs::read_to_string(&path)
		.map_err(|e| format!("cannot read {}: {e}", path.display()))?;
	let mut in_install = false;
	for line in text.lines().map(str::trim) {
		if line.starts_with('[') {
			in_install = line == "[install]";
			continue;
		}
		let Some((key, value)) = line.split_once('=') else {
			continue;
		};
		if in_install && key.trim() == "oracle" {
			return Ok(PathBuf::from(value.trim().trim_matches('"')));
		}
	}
	Err(format!(
		"{} has no [install] oracle = \"...\"; give --install DIR",
		path.display()
	))
}
