//! Probe `tile-companion`: the values the companion-file managers give for every tile of the install's files, in the
//! line form of experiment E53 (harness `tiles_companion`, `tools/parity/tiles_companion/README.md`; rules: spec
//! `spec/data/tile-definitions.md` C1 to C9).
//!
//! ```text
//! probe tile-companion [--install DIR] [--out FILE]
//! ```

use pz_data::tiles::companion::{CompanionFiles, SeamEdge, SpriteModel};

use crate::dump::write_lines;
use crate::options;

const DEFAULT_OUTPUT: &str = ".local/engine/tile_companion.txt";
/// The depth lookup of a name that is in no file, which E53 asks last.
const UNKNOWN_SPRITE: &str = "zz_not_a_tile_0";
const GEOMETRY_KEYS: [&str; 6] = [
	"Surface",
	"ItemHeight",
	"Translucent",
	"OpaquePixelsOnly",
	"UseObjectDepthTexture",
	"CurtainOffset",
];

pub fn run(args: &[String]) -> Result<(), String> {
	let options = options::parse(args, DEFAULT_OUTPUT, &[])?;
	let files = CompanionFiles::load(&options.install, &[]);
	for problem in &files.problems {
		eprintln!("companion problem: {problem}");
	}
	let mut lines = Vec::new();
	lines.extend(seating_lines(&files));
	lines.extend(seam_lines(&files));
	lines.extend(model_lines(&files));
	lines.extend(geometry_lines(&files));
	lines.extend(depth_lines(&files));
	write_lines(&options.output, lines.iter().map(String::as_str))?;
	eprintln!(
		"probe tile-companion: {} lines written to {}",
		lines.len(),
		options.output.display()
	);
	Ok(())
}

fn six(value: f32) -> String {
	format!("{:.6}", f64::from(value))
}

fn triple(values: [f32; 3]) -> String {
	values.map(six).join(",")
}

fn or_nil(value: Option<&str>) -> &str {
	value.unwrap_or("nil")
}

/// `SEAT`: the merged position count, the positions of the stock set and two tile properties. A tile the stock
/// set alone does not find (the second block of a repeated tileset name, quirk Q069) is an `ERR` line.
fn seating_lines(files: &CompanionFiles) -> Vec<String> {
	let Some(stock) = files.seating.sets.last() else {
		return Vec::new();
	};
	stock
		.all_tiles()
		.map(|(tileset, column, row, _)| {
			let key = format!("{tileset}|{column}|{row}");
			let Some(tile) = stock.tile(tileset, column, row) else {
				return format!(
					"ERR|SEAT {tileset}{column}{row}|the stock data set has no such tile"
				);
			};
			let count = files.seating.position_count(tileset, column, row);
			let positions: Vec<String> = tile
				.positions
				.iter()
				.map(|p| format!("{}@{}", p.id, triple(p.translate)))
				.collect();
			let property = |name| or_nil(files.seating.tile_property(tileset, column, row, name));
			format!(
				"SEAT|{key}|{count}|{}|{}|{}",
				positions.join(";"),
				property("BlockLeft"),
				property("BlockRight")
			)
		})
		.collect()
}

/// `SEAM`: the four join lists of the stock set without following a master, and the `master` property.
fn seam_lines(files: &CompanionFiles) -> Vec<String> {
	let Some(stock) = files.seams.sets.last() else {
		return Vec::new();
	};
	stock
		.all_tiles()
		.map(|(tileset, column, row, tile)| {
			let list = |edge| match files.seams.joins((tileset, column, row), edge, false) {
				Some(names) => names.join(","),
				None => "-".to_owned(),
			};
			format!(
				"SEAM|{tileset}|{column}|{row}|E={}|S={}|BE={}|BS={}|master={}",
				list(SeamEdge::East),
				list(SeamEdge::South),
				list(SeamEdge::BelowEast),
				list(SeamEdge::BelowSouth),
				or_nil(tile.property("master"))
			)
		})
		.collect()
}

/// `MODEL`: every value of the stock set's model of a tile.
fn model_lines(files: &CompanionFiles) -> Vec<String> {
	let Some(stock) = files.sprite_models.sets.first() else {
		return Vec::new();
	};
	stock
		.all_tiles()
		.map(|(tileset, column, row, model)| {
			let SpriteModel {
				model_script,
				texture,
				translate,
				rotate,
				scale,
				animation,
				animation_time,
				runtime,
			} = model;
			format!(
				"MODEL|{tileset}|{column}|{row}|{model_script}|{}|{}|{}|{}|{}|{}|{}",
				or_nil(texture.as_deref()),
				triple(*translate),
				triple(*rotate),
				six(*scale),
				or_nil(animation.as_deref()),
				six(*animation_time),
				or_nil(runtime.as_deref())
			)
		})
		.collect()
}

/// `GEOM`: the number of kept shapes and six properties of the stock set's tile.
fn geometry_lines(files: &CompanionFiles) -> Vec<String> {
	let Some(stock) = files.geometry.sets.first() else {
		return Vec::new();
	};
	stock
		.all_tiles()
		.map(|(tileset, column, row, tile)| {
			let properties: Vec<String> = GEOMETRY_KEYS
				.iter()
				.map(|key| format!("{key}={}", or_nil(tile.property(key))))
				.collect();
			format!(
				"GEOM|{tileset}|{column}|{row}|{}|{}",
				tile.shapes.len(),
				properties.join("|")
			)
		})
		.collect()
}

/// `DEPTH`: the sprite each name uses for its depth picture, and one name no file has.
fn depth_lines(files: &CompanionFiles) -> Vec<String> {
	let Some(stock) = files.depth.sets.last() else {
		return Vec::new();
	};
	let mut names: Vec<&str> = stock.sprites().collect();
	names.sort_unstable();
	names
		.into_iter()
		.chain([UNKNOWN_SPRITE])
		.map(|name| format!("DEPTH|{name}|{}", or_nil(files.depth.assigned(name))))
		.collect()
}
