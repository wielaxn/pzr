//! The command line of the offscreen example.

use std::path::PathBuf;

use pz_core::local_config::{oracle_install, repo_root};
use pz_engine_settings::resolve_engine_settings;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::settings::FAITHFUL_PROFILE;
use pz_render_shared::world::{ErosionSetup, StartDate, WorldRecipe, WorldSeed};
use pz_render_vanilla::AdapterPreference;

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
	/// The seed text of the world (`--seed`, default the golden runs' `pzr`).
	pub seed: WorldSeed,
	/// A golden screenshot run whose recorded could-see and can-see flags replace the sight model (`--stock-sight DIR`), to check
	/// the rest of the cut-away rules apart from the model.
	pub stock_sight: Option<PathBuf>,
	/// Golden runs whose recorded can-see flags are used with our own could-see (`--stock-can-see DIR`, repeatable): the cone of the field of
	/// view depends on the light of the player's room, which is not built yet (vision.md V16).
	pub stock_can_see: Vec<PathBuf>,
	/// Golden runs whose recorded seen flags are the memory of the squares the player has seen (`--stock-seen DIR`, repeatable): the picture's light
	/// then has the memory the stock's picture had, whatever the stock did before the shot.
	pub stock_seen: Vec<PathBuf>,
	/// Golden runs whose recorded climate numbers (ambient, night, daylight, desaturation, global light colour) the pictures take
	/// (`--stock-climate DIR`, repeatable): the sky and the ambient of the stock's picture, whatever the weather of its world was.
	pub stock_climate: Vec<PathBuf>,
	/// Golden runs whose recorded light switch states the pictures take (`--stock-lights DIR`, repeatable).
	pub stock_lights: Vec<PathBuf>,
	/// Golden runs whose curtains drawn shut the pictures draw shut (`--stock-curtains DIR`, repeatable).
	pub stock_curtains: Vec<PathBuf>,
	/// Golden runs whose recorded vertex colours (floor and wall top) the pictures take for the squares they list (`--stock-vertices DIR`, repeatable).
	pub stock_vertices: Vec<PathBuf>,
	/// Golden runs whose listed floor items the pictures draw for the scenes they hold (`--stock-items DIR`, repeatable).
	pub stock_items: Vec<PathBuf>,
	/// Writes `<shot>.classes.png` and `<shot>.floors.json` next to the picture (`--classes`).
	pub classes: bool,
	/// The picture of a character shot is what the window's pass makes from the held canvas, through the final pass, not the canvas itself
	/// (`--through-window-pass`).
	pub through_window_pass: bool,
	/// Leaves the played character's body out of the canvas of a character shot and draws it through the window's pass over a held canvas, as the
	/// window client does while the camera moves (`--body-over-canvas`; the picture is then made by the window's pass): it should equal the picture
	/// of `--through-window-pass`, which holds the body in the canvas.
	pub body_over_canvas: bool,
	/// Which doors are open in which shots (`--door-states [SCENE,SCENE=]FILE`, repeatable): a listing of the doors of a golden run, as
	/// `check_door_open.py --states RUN` prints it. A scene list before the `=` limits the file to those shots; none means every shot.
	pub door_states: Vec<DoorStatesFile>,
	/// A folder with `<shot>.tsv` listings, one per shot that has doors to open (`--door-states-dir DIR`), used for the shots no
	/// `--door-states` file applies to.
	pub door_states_dir: Option<PathBuf>,
	/// The profile that decides the render rules (`--profile NAME`; `faithful` unless given, which is what every parity harness uses).
	pub profile: String,
	/// The rules the profile and the `--setting` overrides give (`pz-settings`; docs/design/engine-settings.md).
	pub rules: RenderRules,
	pub command_line: Vec<String>,
}

/// The render rules of a profile with `--setting` pairs on top. Every switch, number and key of the engine is accepted (the names are
/// the engine's one registry: the client takes the same), though only the render ones change the picture.
fn rules_for(
	profile: &str,
	setting_overrides: &[String],
) -> Result<RenderRules, String> {
	let mut pairs = vec![format!("profile={profile}")];
	pairs.extend(setting_overrides.iter().cloned());
	let settings =
		resolve_engine_settings(None, &pairs).map_err(|e| format!("--profile {profile}: {e}"))?;
	Ok(RenderRules::from_settings(&settings.switches).with_numbers(&settings.numbers))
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
		let mut stock_sight = None;
		let mut stock_can_see = Vec::new();
		let mut stock_seen = Vec::new();
		let mut stock_climate = Vec::new();
		let mut stock_lights = Vec::new();
		let mut stock_curtains = Vec::new();
		let mut stock_vertices = Vec::new();
		let mut stock_items = Vec::new();
		let mut classes = false;
		let mut through_window_pass = false;
		let mut body_over_canvas = false;
		let mut door_states = Vec::new();
		let mut door_states_dir = None;
		let mut profile = FAITHFUL_PROFILE.to_owned();
		let mut setting_overrides = Vec::new();
		let mut erosion = ErosionSetup::default_in(&repo_root());
		let mut seed = WorldSeed::default();
		let mut rest = args.iter();
		while let Some(flag) = rest.next() {
			if flag == "--software" {
				adapter = AdapterPreference::SoftwareOnly;
				continue;
			}
			if flag == "--classes" {
				classes = true;
				continue;
			}
			if flag == "--through-window-pass" {
				through_window_pass = true;
				continue;
			}
			if flag == "--body-over-canvas" {
				body_over_canvas = true;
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
				"--stock-sight" => stock_sight = Some(PathBuf::from(value)),
				"--stock-can-see" => stock_can_see.push(PathBuf::from(value)),
				"--stock-seen" => stock_seen.push(PathBuf::from(value)),
				"--stock-climate" => stock_climate.push(PathBuf::from(value)),
				"--stock-lights" => stock_lights.push(PathBuf::from(value)),
				"--stock-curtains" => stock_curtains.push(PathBuf::from(value)),
				"--stock-vertices" => stock_vertices.push(PathBuf::from(value)),
				"--stock-items" => stock_items.push(PathBuf::from(value)),
				"--door-states" => door_states.push(DoorStatesFile::parse(value)),
				"--door-states-dir" => door_states_dir = Some(PathBuf::from(value)),
				"--profile" => profile = value.clone(),
				"--setting" => setting_overrides.push(value.clone()),
				"--seed" => seed = WorldSeed::new(value.clone()),
				"--draw-table" => erosion.draw_table = PathBuf::from(value),
				"--start-date" => erosion.start = parse_start_date(value)?,
				"--erosion-clock" => {
					erosion.clock = value.parse().map_err(|_| format!("bad clock {value:?}"))?;
				}
				other => return Err(format!("unknown option {other}")),
			}
		}
		let run_id = run_id.unwrap_or_else(default_run_id);
		let rules = rules_for(&profile, &setting_overrides)?;
		Ok(Options {
			scenes,
			out: out.unwrap_or_else(|| repo_root().join(RENDERS_FOLDER).join(&run_id)),
			size,
			install: match install {
				Some(path) => path,
				None => oracle_install().map_err(|e| format!("{e}; give --install DIR"))?,
			},
			adapter,
			run_id,
			only,
			probes,
			ties,
			erosion,
			seed,
			stock_sight,
			stock_can_see,
			stock_seen,
			stock_climate,
			stock_lights,
			stock_curtains,
			stock_vertices,
			stock_items,
			classes,
			through_window_pass,
			body_over_canvas,
			door_states,
			door_states_dir,
			profile,
			rules,
			command_line: args.to_vec(),
		})
	}

	/// What the world of this run is made from.
	pub fn recipe(&self) -> WorldRecipe {
		let mut recipe = WorldRecipe::new(&self.install, self.erosion.clone());
		recipe.seed = self.seed.clone();
		recipe
	}

	/// Whether a shot passes the `--only` filter.
	pub fn wants(
		&self,
		shot_name: &str,
	) -> bool {
		self.only.as_ref().is_none_or(|text| shot_name.contains(text.as_str()))
	}
}

/// A listing of open doors and the shots it applies to.
pub struct DoorStatesFile {
	/// The shot names it applies to; empty: all.
	pub shots: Vec<String>,
	pub path: PathBuf,
}

impl DoorStatesFile {
	fn parse(text: &str) -> DoorStatesFile {
		match text.split_once('=') {
			Some((shots, path)) => DoorStatesFile {
				shots: shots.split(',').map(str::to_owned).collect(),
				path: PathBuf::from(path),
			},
			None => DoorStatesFile {
				shots: Vec::new(),
				path: PathBuf::from(text),
			},
		}
	}
}

impl Options {
	/// The doors open in a shot: those of the last `--door-states` listing that applies to it, else of its file in the folder (none: every
	/// door closed, as the map holds them).
	pub fn open_doors_for(
		&self,
		shot_name: &str,
	) -> Result<std::collections::HashSet<(i32, i32, i32)>, String> {
		let explicit = self
			.door_states
			.iter()
			.rev()
			.find(|f| f.shots.is_empty() || f.shots.iter().any(|s| s == shot_name))
			.map(|f| f.path.clone());
		let in_folder = self
			.door_states_dir
			.as_ref()
			.map(|dir| dir.join(format!("{shot_name}.tsv")))
			.filter(|path| path.exists());
		let Some(path) = explicit.or(in_folder) else {
			return Ok(Default::default());
		};
		let text = std::fs::read_to_string(&path)
			.map_err(|e| format!("cannot read {}: {e}", path.display()))?;
		Ok(pz_render_shared::world::door_states::open_doors_from_listing(&text))
	}
}

/// A bare name is a file of the committed scene folder; anything else is a path.
fn scene_path(value: &str) -> PathBuf {
	if value.contains('/') || value.ends_with(".json") {
		return PathBuf::from(value);
	}
	repo_root().join(SCENES_FOLDER).join(format!("{value}.json"))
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

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_setting_of_any_plugin_is_accepted_and_a_render_one_changes_the_rules() {
		let set = |pairs: &[&str]| {
			let pairs: Vec<String> = pairs.iter().map(|p| (*p).to_owned()).collect();
			rules_for("faithful", &pairs)
		};
		assert!(set(&["extra-wall-clearance=true", "quirk-camera-pan-clock=false"]).is_ok());
		assert!(set(&["toggle-to-sneak=false", "number.extra-wall-clearance-tiles=0.2"]).is_ok());
		assert!(set(&["extra-3d-character=true"]).expect("rules").character_model_3d);
		let text = set(&["extra-nonsense=true"]).unwrap_err();
		assert!(text.contains("extra-nonsense") && text.contains("extra-3d-character"), "{text}");
	}
}
