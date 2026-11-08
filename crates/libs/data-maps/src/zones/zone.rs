//! One zone: a name, a type, a level and a shape (spec map-extras.md Z1, Z6, Z7).

use super::outline::{self, WidenedLine};

/// Z7: the bounds a zone with no usable outline keeps, so that no chunk holds it.
pub const NO_BOUNDS_ORIGIN: i32 = i32::MAX;
/// Z7: the width and height of those bounds.
pub const NO_BOUNDS_SIZE: i32 = 2;

/// A value in a zone's `properties` table (Z1): text, number or boolean.
#[derive(Debug, Clone, PartialEq)]
pub enum PropertyValue {
	Text(String),
	Number(f64),
	Boolean(bool),
}

/// The shape of a zone (Z1). Points are world squares as written, x then y.
#[derive(Debug, Clone, PartialEq)]
pub enum ZoneGeometry {
	Rectangle,
	/// Not closed: the first point is not repeated.
	Polygon {
		points: Vec<f64>,
	},
	/// A line; with a width it covers the squares around it (Z6), without it covers none.
	Polyline {
		points: Vec<f64>,
		line_width: Option<i32>,
	},
}

/// A zone of the world.
#[derive(Debug, Clone, PartialEq)]
pub struct Zone {
	pub name: String,
	pub kind: String,
	pub z: i32,
	/// The bounds (Z7): the rectangle itself, the outline of a widened polyline, else the no-bounds values.
	pub x: i32,
	pub y: i32,
	pub width: i32,
	pub height: i32,
	pub geometry: ZoneGeometry,
	pub properties: Vec<(String, PropertyValue)>,
}

impl Zone {
	/// Z1: a rectangle zone.
	pub fn rectangle(
		name: &str,
		kind: &str,
		(x, y, z): (i32, i32, i32),
		(width, height): (i32, i32),
	) -> Zone {
		Zone {
			name: name.to_owned(),
			kind: kind.to_owned(),
			z,
			x,
			y,
			width,
			height,
			geometry: ZoneGeometry::Rectangle,
			properties: Vec::new(),
		}
	}

	/// Z1, Z7: a polygon or polyline zone. A widened polyline gets the bounds of its outline; the others keep the
	/// no-bounds values.
	pub fn with_geometry(name: &str, kind: &str, z: i32, geometry: ZoneGeometry) -> Zone {
		let mut zone = Zone {
			name: name.to_owned(),
			kind: kind.to_owned(),
			z,
			x: NO_BOUNDS_ORIGIN,
			y: NO_BOUNDS_ORIGIN,
			width: NO_BOUNDS_SIZE,
			height: NO_BOUNDS_SIZE,
			geometry,
			properties: Vec::new(),
		};
		if let Some(line) = zone.widened_line() {
			let bounds = line.bounds();
			zone.x = bounds.x;
			zone.y = bounds.y;
			zone.width = bounds.width;
			zone.height = bounds.height;
		}
		zone
	}

	/// The number of coordinates the zone's point list holds (what Lua's point list shows).
	pub fn point_value_count(&self) -> usize {
		match &self.geometry {
			ZoneGeometry::Rectangle => 0,
			ZoneGeometry::Polygon { points } | ZoneGeometry::Polyline { points, .. } => {
				points.len()
			}
		}
	}

	pub fn is_rectangle(&self) -> bool {
		matches!(self.geometry, ZoneGeometry::Rectangle)
	}

	/// The outline of a polyline that has a width.
	fn widened_line(&self) -> Option<WidenedLine> {
		match &self.geometry {
			ZoneGeometry::Polyline {
				points,
				line_width: Some(width),
			} => WidenedLine::new(points, *width),
			_ => None,
		}
	}

	/// Whether the zone has real bounds, so that chunks hold it (Z7).
	pub fn has_bounds(&self) -> bool {
		self.x != NO_BOUNDS_ORIGIN
	}

	/// Z6: whether the square (x, y) of level `z` is in the zone.
	pub fn holds_square(&self, x: i32, y: i32, z: i32) -> bool {
		if z != self.z || !self.has_bounds() {
			return false;
		}
		match &self.geometry {
			ZoneGeometry::Rectangle => {
				self.x <= x
					&& i64::from(x) < i64::from(self.x) + i64::from(self.width)
					&& self.y <= y
					&& i64::from(y) < i64::from(self.y) + i64::from(self.height)
			}
			ZoneGeometry::Polygon { .. } => false,
			ZoneGeometry::Polyline { .. } => self
				.widened_line()
				.is_some_and(|line| line.holds_point(f64::from(x) + 0.5, f64::from(y) + 0.5)),
		}
	}

	/// Z6: the squares of a polygon zone are found by their centres (a polygon has no chunk bounds, so the
	/// lookup by square never reaches it; this is the shape test itself).
	pub fn polygon_holds_centre_of(&self, x: i32, y: i32) -> bool {
		match &self.geometry {
			ZoneGeometry::Polygon { points } => {
				outline::polygon_holds_point(points, f64::from(x) + 0.5, f64::from(y) + 0.5)
			}
			_ => false,
		}
	}

	/// The value of a property, when the zone has it.
	pub fn property(&self, name: &str) -> Option<&PropertyValue> {
		self.properties
			.iter()
			.find(|(n, _)| n == name)
			.map(|(_, v)| v)
	}
}
