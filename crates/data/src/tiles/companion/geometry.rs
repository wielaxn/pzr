//! `tileGeometry.txt` (spec tile-definitions.md C5): the invisible volume a tile fills for the depth picture, and
//! the tile's depth and curtain properties. Client only.

use super::grammar::{
	AddressForm, CompanionBlock, NumberForm, read_address, read_companion_text, read_version,
};
use super::tileset::{FileRead, TileDataSet, read_tilesets};

/// C2: the accepted versions; version 2 writes whole numbers that are ten-thousandths.
const FIRST_VERSION: i32 = 1;
const LAST_VERSION: i32 = 2;
const WHOLE_NUMBER_VERSION: i32 = 2;
/// C5: the polygon plane words and the rotation (degrees) a polygon gets for its plane when it names none.
const PLANE_DEFAULT_ROTATIONS: [(&str, Plane, [f32; 3]); 3] = [
	("XY", Plane::XY, [0.0, 0.0, 0.0]),
	("XZ", Plane::XZ, [90.0, 0.0, 0.0]),
	("YZ", Plane::YZ, [0.0, 270.0, 0.0]),
];

/// The plane a polygon lies in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plane {
	XY,
	XZ,
	YZ,
}

/// One shape of a tile's volume.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
	Box {
		translate: [f32; 3],
		rotate: [f32; 3],
		min: [f32; 3],
		max: [f32; 3],
	},
	Cylinder {
		translate: [f32; 3],
		rotate: [f32; 3],
		radius1: f32,
		radius2: f32,
		height: f32,
	},
	Polygon {
		translate: [f32; 3],
		rotate: [f32; 3],
		plane: Plane,
		points: Vec<[f32; 2]>,
	},
}

/// The kept shapes of a tile and its text properties (`Translucent`, `UseObjectDepthTexture`, `OpaquePixelsOnly`,
/// `Surface`, `ItemHeight`, `CurtainOffset` in stock).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GeometryTile {
	pub shapes: Vec<Shape>,
	pub properties: Vec<(String, String)>,
}

impl GeometryTile {
	pub fn property(&self, key: &str) -> Option<&str> {
		self.properties
			.iter()
			.rev()
			.find(|(k, _)| k == key)
			.map(|(_, v)| v.as_str())
	}
}

pub type GeometrySet = TileDataSet<GeometryTile>;

/// C5: reads one geometry file. A read error (a number that is not one) ends the reading and keeps the tiles read
/// before it. Every tile is kept, with or without shapes.
pub fn read_geometry(source: &str, text: &str) -> FileRead<GeometryTile> {
	let Some(top) = read_companion_text(text) else {
		return (TileDataSet::empty(source), Vec::new());
	};
	let version = match read_version(&top) {
		Some(v) if (FIRST_VERSION..=LAST_VERSION).contains(&v) => v,
		other => {
			let problem = format!("geometry: version {other:?} is not read");
			return (TileDataSet::empty(source), vec![problem]);
		}
	};
	let numbers = if version >= WHOLE_NUMBER_VERSION {
		NumberForm::TenThousandthsJoinedByX
	} else {
		NumberForm::DecimalJoinedByX
	};
	read_tilesets(source, &top, |_, tile| {
		let text = tile.value("xy").ok_or("a tile has no xy")?;
		let address = read_address(text, AddressForm::JoinedByX)
			.ok_or_else(|| format!("bad tile address {text:?}"))?;
		let mut geometry = GeometryTile::default();
		for block in &tile.children {
			match block.kind.as_str() {
				"box" => geometry.shapes.extend(read_box(block, numbers)?),
				"cylinder" => geometry.shapes.extend(read_cylinder(block, numbers)?),
				"polygon" => geometry.shapes.extend(read_polygon(block, numbers)?),
				"properties" => geometry.properties = block.pairs(),
				_ => {}
			}
		}
		Ok(Some((address, geometry)))
	})
}

/// A vector entry of a shape: `Ok(None)` when the key is missing, an error when it is not numbers.
fn vector(
	block: &CompanionBlock,
	key: &str,
	numbers: NumberForm,
) -> Result<Option<[f32; 3]>, String> {
	block
		.value(key)
		.map(|text| {
			numbers
				.read_vector(text)
				.ok_or_else(|| format!("bad {key} {text:?}"))
		})
		.transpose()
}

fn number(block: &CompanionBlock, key: &str, numbers: NumberForm) -> Result<Option<f32>, String> {
	block
		.value(key)
		.map(|text| {
			numbers
				.read_number(text)
				.ok_or_else(|| format!("bad {key} {text:?}"))
		})
		.transpose()
}

/// C5: a box needs `translate`, `rotate`, `min` and `max`.
fn read_box(block: &CompanionBlock, numbers: NumberForm) -> Result<Option<Shape>, String> {
	let (translate, rotate) = (
		vector(block, "translate", numbers)?,
		vector(block, "rotate", numbers)?,
	);
	let (min, max) = (
		vector(block, "min", numbers)?,
		vector(block, "max", numbers)?,
	);
	Ok(match (translate, rotate, min, max) {
		(Some(translate), Some(rotate), Some(min), Some(max)) => Some(Shape::Box {
			translate,
			rotate,
			min,
			max,
		}),
		_ => None,
	})
}

/// C5: a cylinder needs `translate`, `rotate`, `radius1` above 0, `radius2` above 0 and `height` 0 or more.
fn read_cylinder(block: &CompanionBlock, numbers: NumberForm) -> Result<Option<Shape>, String> {
	let (translate, rotate) = (
		vector(block, "translate", numbers)?,
		vector(block, "rotate", numbers)?,
	);
	let radius1 = number(block, "radius1", numbers)?;
	let radius2 = number(block, "radius2", numbers)?;
	let height = number(block, "height", numbers)?;
	Ok(match (translate, rotate, radius1, radius2, height) {
		(Some(translate), Some(rotate), Some(radius1), Some(radius2), Some(height))
			if radius1 > 0.0 && radius2 > 0.0 && height >= 0.0 =>
		{
			Some(Shape::Cylinder {
				translate,
				rotate,
				radius1,
				radius2,
				height,
			})
		}
		_ => None,
	})
}

/// C5: a polygon needs `translate`, a `plane` of `XY`, `XZ` or `YZ` and `points`; `rotate` defaults by plane.
fn read_polygon(block: &CompanionBlock, numbers: NumberForm) -> Result<Option<Shape>, String> {
	let translate = vector(block, "translate", numbers)?;
	let rotate = vector(block, "rotate", numbers)?;
	let plane = block.value("plane").and_then(|word| {
		PLANE_DEFAULT_ROTATIONS
			.iter()
			.find(|(w, _, _)| *w == word.trim())
	});
	let (Some(translate), Some(&(_, plane, default_rotation)), Some(points)) =
		(translate, plane, block.value("points"))
	else {
		return Ok(None);
	};
	let points = points
		.split_whitespace()
		.map(|pair| {
			numbers
				.read_vector::<2>(pair)
				.ok_or_else(|| format!("bad point {pair:?}"))
		})
		.collect::<Result<Vec<_>, _>>()?;
	Ok(Some(Shape::Polygon {
		translate,
		rotate: rotate.unwrap_or(default_rotation),
		plane,
		points,
	}))
}

/// The geometry data sets in list order: the stock set `game` first, then the enabled mods in their order.
#[derive(Debug, Clone, Default)]
pub struct GeometryManager {
	pub sets: Vec<GeometrySet>,
}

impl GeometryManager {
	/// C8: the properties are applied set by set, so a later (mod) set overrides an earlier one.
	pub fn tile_property(&self, tileset: &str, column: i32, row: i32, key: &str) -> Option<&str> {
		self.sets
			.iter()
			.filter_map(|set| set.tile(tileset, column, row)?.property(key))
			.next_back()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const V2: &str = "tileGeometry { VERSION = 2, tileset { name = bed_01,
        tile { xy = 0x0,
            box { translate = 0x0x0, rotate = 0x0x0, min = -4500x0x-6000, max = 5000x7200x3700, }
            box { translate = 0x0x0, min = 0x0x0, max = 1x1x1, }
            cylinder { translate = 560x4592x482, rotate = 2700000x0x0, radius1 = 2679, radius2 = 2679, height = 1938, }
            cylinder { translate = 0x0x0, rotate = 0x0x0, radius1 = 0, radius2 = 5, height = 1, }
            cylinder { translate = 0x0x0, rotate = 0x0x0, radius1 = 3, radius2 = 5, height = -1, }
            polygon { translate = 78x0x4917, plane = XZ, points = -4534x6057 -471x3378, }
            polygon { translate = 0x0x0, rotate = 1x2x3, plane = YZ, points = 1x1, }
            polygon { translate = 0x0x0, plane = AB, points = 1x1, }
            polygon { plane = XY, points = 1x1, }
            properties { Surface = 29, Translucent = true, } }
        tile { xy = 1x0, } } }";

	#[test]
	fn version_2_scales_whole_numbers_and_drops_shapes_that_miss_a_required_value() {
		let (set, problems) = read_geometry("game", V2);
		assert!(problems.is_empty(), "{problems:?}");
		let tile = set.tile("bed_01", 0, 0).unwrap();
		assert_eq!(
			tile.shapes.len(),
			4,
			"a box, two cylinders and two polygons are dropped"
		);
		assert_eq!(
			tile.shapes[0],
			Shape::Box {
				translate: [0.0; 3],
				rotate: [0.0; 3],
				min: [-0.45, 0.0, -0.6],
				max: [0.5, 0.72, 0.37]
			}
		);
		let Shape::Cylinder {
			rotate, radius1, ..
		} = tile.shapes[1]
		else {
			panic!("a cylinder");
		};
		assert_eq!((rotate, radius1), ([270.0, 0.0, 0.0], 0.2679));
		let Shape::Polygon {
			rotate,
			plane,
			points,
			..
		} = &tile.shapes[2]
		else {
			panic!("a polygon");
		};
		assert_eq!(
			(*rotate, *plane, points.len()),
			([90.0, 0.0, 0.0], Plane::XZ, 2)
		);
		let Shape::Polygon { rotate, .. } = tile.shapes[3] else {
			panic!("a polygon");
		};
		assert_eq!(rotate, [0.0001, 0.0002, 0.0003]);
		assert_eq!(tile.property("Surface"), Some("29"));
		assert_eq!(tile.property("Missing"), None);
		assert!(
			set.tile("bed_01", 1, 0).unwrap().shapes.is_empty(),
			"a tile without shapes is kept"
		);
	}

	#[test]
	fn version_1_reads_decimals_and_the_yz_polygon_default_rotation() {
		let text = "tileGeometry { VERSION = 1, tileset { name = a, tile { xy = 2x1,
            box { translate = 0.5x0x0, rotate = 0x0x0, min = -1.5x0x0, max = 1.5x2x1, }
            polygon { translate = 0x0x0, plane = YZ, points = 1.5x2.5, } } } }";
		let (set, problems) = read_geometry("game", text);
		assert!(problems.is_empty());
		let tile = set.tile("a", 2, 1).unwrap();
		assert!(matches!(
			tile.shapes[0],
			Shape::Box {
				translate: [0.5, 0.0, 0.0],
				..
			}
		));
		let Shape::Polygon { rotate, points, .. } = &tile.shapes[1] else {
			panic!("a polygon");
		};
		assert_eq!((*rotate, points[0]), ([0.0, 270.0, 0.0], [1.5, 2.5]));
	}

	#[test]
	fn versions_out_of_range_and_bad_numbers_read_nothing_or_what_came_before() {
		assert_eq!(read_geometry("game", "g { VERSION = 3, }").1.len(), 1);
		assert_eq!(read_geometry("game", "g { }").1.len(), 1);
		let text = "g { VERSION = 2, tileset { name = a, tile { xy = 0x0, } tile { xy = 1x0, box { translate = ax0x0, rotate = 0x0x0, min = 0x0x0, max = 0x0x0, } } } }";
		let (set, problems) = read_geometry("game", text);
		assert_eq!((set.tile_count(), problems.len()), (1, 1));
	}

	#[test]
	fn a_later_set_overrides_a_property() {
		let modded = "g { VERSION = 2, tileset { name = bed_01, tile { xy = 0x0, properties { Surface = 7, } } } }";
		let manager = GeometryManager {
			sets: vec![read_geometry("game", V2).0, read_geometry("mod", modded).0],
		};
		assert_eq!(manager.tile_property("bed_01", 0, 0, "Surface"), Some("7"));
		assert_eq!(
			manager.tile_property("bed_01", 0, 0, "Translucent"),
			Some("true")
		);
		assert_eq!(manager.tile_property("bed_01", 9, 9, "Surface"), None);
	}
}
