//! Probe lines for spawn regions and spawn points (harness `map_extras`; spec `spec/data/map-extras.md` S1 to S3
//! and `spec/data/server-options.md` S2). The lines have the text form the oracle probe `spawn_probe.lua` prints,
//! one JSON object per line with the case name, so the compare script can set them beside the golden runs.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use pz_data::maps::lua_tables::Value;
use pz_data::maps::spawn_points::{
	PointFileSource, ProfessionPoints, SpawnPoint, SpawnRegion, read_spawn_regions,
};
use pz_data::options::server_start::default_spawn_regions_text;
use pz_probe_kit::json;

/// The server name of the oracle runs (the default region file names `<server>_spawnpoints.lua`).
const SERVER_NAME: &str = "pzr_oracle";

/// Point files from the install, and files of the server's settings folder by name.
pub(crate) struct Files {
	pub(crate) install: PathBuf,
	pub(crate) server: HashMap<String, PathBuf>,
}

impl PointFileSource for Files {
	fn install_file(&self, path: &str) -> Option<String> {
		std::fs::read(self.install.join(path))
			.ok()
			.map(|b| String::from_utf8_lossy(&b).into_owned())
	}

	fn server_file(&self, name: &str) -> Option<String> {
		let path = self.server.get(name)?;
		std::fs::read(path)
			.ok()
			.map(|b| String::from_utf8_lossy(&b).into_owned())
	}
}

/// Lines for the default region file and, when given, a custom region file with its server point files.
pub fn lines(
	install: &Path,
	custom: Option<(&Path, HashMap<String, PathBuf>)>,
) -> Result<Vec<String>, String> {
	let mut out = Vec::new();
	let default_files = Files {
		install: install.to_owned(),
		server: HashMap::new(),
	};
	out.extend(case_lines(
		"default",
		&default_spawn_regions_text(SERVER_NAME),
		&default_files,
	)?);
	if let Some((regions_file, server)) = custom {
		let text = std::fs::read(regions_file)
			.map(|b| String::from_utf8_lossy(&b).into_owned())
			.map_err(|e| format!("cannot read {}: {e}", regions_file.display()))?;
		let files = Files {
			install: install.to_owned(),
			server,
		};
		out.extend(case_lines("custom", &text, &files)?);
	}
	Ok(out)
}

fn case_lines(case: &str, regions_text: &str, files: &Files) -> Result<Vec<String>, String> {
	let result = read_spawn_regions(regions_text, files).map_err(|e| format!("{case}: {e}"))?;
	let mut out = Vec::new();
	for problem in &result.problems {
		out.push(line(case, "problem", problem));
	}
	for (index, region) in result.regions.iter().enumerate() {
		out.extend(region_lines(case, index + 1, region));
	}
	Ok(out)
}

fn line(case: &str, kind: &str, text: &str) -> String {
	json::object(&[
		("kind".into(), json::string(&format!("spawn_{kind}"))),
		("case".into(), json::string(case)),
		("text".into(), json::string(text)),
	])
}

fn region_lines(case: &str, number: usize, region: &SpawnRegion) -> Vec<String> {
	let nil = |value: &Option<String>| value.clone().unwrap_or_else(|| "<nil>".to_owned());
	let mut out = vec![line(
		case,
		"line",
		&format!(
			"region\t{number}\t{}\tfile={}\tserverfile={}\tpoints=table",
			region.name,
			nil(&region.file),
			nil(&region.server_file)
		),
	)];
	for (profession, points) in &region.points.professions {
		match points {
			ProfessionPoints::NotAList(value) => {
				out.push(line(
					case,
					"line",
					&format!(
						"point\t{number}\t{profession}\tnot-a-list\t{}",
						lua_type(value)
					),
				));
			}
			ProfessionPoints::List(list) => {
				for (index, point) in list.iter().enumerate() {
					out.push(line(
						case,
						"line",
						&format!(
							"point\t{number}\t{profession}\t{}\t{}",
							index + 1,
							point_text(point)
						),
					));
				}
			}
		}
	}
	out
}

fn point_text(point: &SpawnPoint) -> String {
	match point {
		SpawnPoint::NotATable(value) => format!("{}:{}", lua_type(value), lua_text(value)),
		SpawnPoint::Fields(fields) => fields
			.iter()
			.map(|(name, value)| format!("{name}={}", lua_text(value)))
			.collect::<Vec<_>>()
			.join(","),
	}
}

fn lua_type(value: &Value) -> &'static str {
	match value {
		Value::Nil => "nil",
		Value::Boolean(_) => "boolean",
		Value::Number(_) => "number",
		Value::Text(_) => "string",
		Value::Table(_) | Value::Handle(_) => "table",
	}
}

/// Lua's `tostring` for the values of a point.
fn lua_text(value: &Value) -> String {
	match value {
		Value::Nil => "nil".to_owned(),
		Value::Boolean(b) => b.to_string(),
		Value::Number(n) if n.fract() == 0.0 && n.abs() < 1.0e15 => format!("{}", *n as i64),
		Value::Number(n) => format!("{n}"),
		Value::Text(t) => t.clone(),
		Value::Table(_) | Value::Handle(_) => "table".to_owned(),
	}
}
