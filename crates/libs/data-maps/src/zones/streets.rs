//! Street files and the `Nav` zones made from them (spec map-extras.md N1, N2).
//!
//! N2 says only that straight runs become rectangles cut into pieces of at most 512 squares and other runs become
//! polylines. The details below were fitted to the 2703 street zones of experiment E23 (every zone's type,
//! bounds and point count equal, including the one refused for its size) and are listed as a question in
//! `spec/QUESTIONS.md`: coordinates are cut to whole squares; a segment is straight when its two ends share x or
//! y; a bend of crooked segments becomes one polyline until its extent would pass 512 squares, then a new one
//! starts at the last point; the polyline lists each segment's two ends (so a run of n points holds 4 (n - 1)
//! numbers).

use super::zone::{Zone, ZoneGeometry};
use pz_data::xml::{Element, parse_xml};

/// N1: the only version read.
const STREETS_VERSION: &str = "1";
/// N1: the width of a street that names none.
const DEFAULT_STREET_WIDTH: i32 = 5;
/// N2: the longest rectangle piece, and the most a polyline run spans, in squares.
const MOST_PIECE_SQUARES: i32 = 512;
/// N2: street names with these words are not turned into zones.
const SKIPPED_NAME_WORDS: [&str; 2] = ["Railroad", "Branch Line"];
/// The zone type of a street.
pub const NAV_ZONE_TYPE: &str = "Nav";

/// A named street: a line of points and a width.
#[derive(Debug, Clone, PartialEq)]
pub struct Street {
	pub name: String,
	pub width: i32,
	pub points: Vec<(f64, f64)>,
}

/// N1: reads a street file. Any problem (wrong version, a foreign element, an empty name, a street without
/// points, a coordinate that is not a number) refuses the whole file.
pub fn read_streets(text: &str) -> Result<Vec<Street>, String> {
	let root = parse_xml(text).map_err(|e| e.to_string())?;
	if root.tag != "streets" {
		return Err(format!("the root element is {}, not streets", root.tag));
	}
	if root.attribute("version") != Some(STREETS_VERSION) {
		return Err("the version is not 1".to_owned());
	}
	root.children.iter().map(street_of).collect()
}

fn street_of(element: &Element) -> Result<Street, String> {
	if element.tag != "street" {
		return Err(format!("unexpected element {}", element.tag));
	}
	let name = element.attribute("name").unwrap_or("").to_owned();
	if name.is_empty() {
		return Err("a street has no name".to_owned());
	}
	let width = match element.attribute("width") {
		None => DEFAULT_STREET_WIDTH,
		Some(text) => text
			.trim()
			.parse::<f64>()
			.ok()
			.filter(|w| w.is_finite())
			.map(|w| w as i32)
			.ok_or_else(|| format!("street {name}: width {text} is not a number"))?,
	};
	let points: Vec<(f64, f64)> = element
		.child("points")
		.map(|list| list.children.iter().map(|p| point_of(p, &name)).collect())
		.unwrap_or_else(|| Ok(Vec::new()))?;
	if points.is_empty() {
		return Err(format!("street {name} has no points"));
	}
	Ok(Street {
		name,
		width,
		points,
	})
}

fn point_of(element: &Element, street: &str) -> Result<(f64, f64), String> {
	let coordinate = |key: &str| {
		element
			.attribute(key)
			.and_then(|text| text.trim().parse::<f64>().ok())
			.filter(|v| v.is_finite())
			.ok_or_else(|| format!("street {street}: point {key} is not a number"))
	};
	Ok((coordinate("x")?, coordinate("y")?))
}

/// N2: the `Nav` zones of the streets, in street order.
pub fn nav_zones(streets: &[Street]) -> Vec<Zone> {
	let mut zones = Vec::new();
	for street in streets {
		if SKIPPED_NAME_WORDS
			.iter()
			.any(|word| street.name.contains(word))
		{
			continue;
		}
		add_street_zones(street, &mut zones);
	}
	zones
}

type Square = (i32, i32);

fn add_street_zones(street: &Street, zones: &mut Vec<Zone>) {
	let points: Vec<Square> = street
		.points
		.iter()
		.map(|&(x, y)| (x as i32, y as i32))
		.collect();
	let mut bend: Vec<Square> = Vec::new();
	for pair in points.windows(2) {
		let (from, to) = (pair[0], pair[1]);
		if from.0 == to.0 || from.1 == to.1 {
			finish_bend(&mut bend, street.width, zones);
			add_straight_pieces(from, to, street.width, zones);
		} else {
			if bend.is_empty() {
				bend.push(from);
			}
			extend_bend(&mut bend, to, street.width, zones);
		}
	}
	finish_bend(&mut bend, street.width, zones);
}

/// Cuts a straight segment into rectangles of at most 512 squares, from its lower end.
fn add_straight_pieces(from: Square, to: Square, width: i32, zones: &mut Vec<Zone>) {
	let horizontal = from.1 == to.1;
	let (low, length) = if horizontal {
		(from.0.min(to.0), (to.0 - from.0).abs())
	} else {
		(from.1.min(to.1), (to.1 - from.1).abs())
	};
	let side_start = (if horizontal { from.1 } else { from.0 }) - width / 2;
	let mut done = 0;
	while done < length {
		let piece = (length - done).min(MOST_PIECE_SQUARES);
		let (origin, size) = if horizontal {
			((low + done, side_start), (piece, width))
		} else {
			((side_start, low + done), (width, piece))
		};
		zones.push(Zone::rectangle(
			"",
			NAV_ZONE_TYPE,
			(origin.0, origin.1, 0),
			size,
		));
		done += piece;
	}
}

/// Adds a point to the current run of crooked segments; when the run would span more than 512 squares, the run
/// so far becomes a zone and a new run starts at its last point.
fn extend_bend(bend: &mut Vec<Square>, next: Square, width: i32, zones: &mut Vec<Zone>) {
	if bend.len() >= 2 && extent_with(bend, next) > MOST_PIECE_SQUARES {
		let last = bend[bend.len() - 1];
		finish_bend(bend, width, zones);
		bend.push(last);
	}
	bend.push(next);
}

fn extent_with(bend: &[Square], next: Square) -> i32 {
	let all = || bend.iter().copied().chain(std::iter::once(next));
	let span = |pick: fn(&Square) -> i32| {
		let (low, high) = all().fold((i32::MAX, i32::MIN), |(low, high), p| {
			(low.min(pick(&p)), high.max(pick(&p)))
		});
		high - low
	};
	span(|p| p.0).max(span(|p| p.1))
}

fn finish_bend(bend: &mut Vec<Square>, width: i32, zones: &mut Vec<Zone>) {
	if bend.len() >= 2 {
		let mut points = Vec::with_capacity(bend.len() * 4);
		for pair in bend.windows(2) {
			points.extend([pair[0].0, pair[0].1, pair[1].0, pair[1].1].map(f64::from));
		}
		zones.push(Zone::with_geometry(
			"",
			NAV_ZONE_TYPE,
			0,
			ZoneGeometry::Polyline {
				points,
				line_width: Some(width),
			},
		));
	}
	bend.clear();
}

#[cfg(test)]
mod tests {
	use super::*;

	fn street(name: &str, width: i32, points: &[(f64, f64)]) -> Street {
		Street {
			name: name.to_owned(),
			width,
			points: points.to_vec(),
		}
	}

	#[test]
	fn a_street_file_is_read_with_default_width() {
		let text = r#"<streets version="1"><street name="A"><points><point x="1.5" y="2"/><point x="9" y="2"/></points></street></streets>"#;
		let streets = read_streets(text).unwrap();
		assert_eq!(streets, vec![street("A", 5, &[(1.5, 2.0), (9.0, 2.0)])]);
	}

	#[test]
	fn a_wrong_version_a_foreign_element_or_a_nameless_street_refuses_the_file() {
		let head = r#"<streets version="2"></streets>"#;
		assert!(read_streets(head).is_err());
		assert!(read_streets(r#"<streets version="1"><road/></streets>"#).is_err());
		assert!(read_streets(r#"<streets version="1"><street name=""><points><point x="1" y="1"/></points></street></streets>"#).is_err());
		assert!(
			read_streets(r#"<streets version="1"><street name="A"><points/></street></streets>"#)
				.is_err()
		);
		assert!(read_streets(r#"<streets version="1"><street name="A"><points><point x="a" y="1"/></points></street></streets>"#).is_err());
		assert!(read_streets("<streets").is_err());
		assert!(read_streets("").is_err());
	}

	#[test]
	fn a_long_straight_run_is_cut_into_pieces_of_at_most_512_squares() {
		// E23: Oak St (width 8) gives a piece of 512 and one of 120 for the run 10977 to 11609.
		let zones = nav_zones(&[street("Oak St", 8, &[(10977.0, 6751.0), (11609.5, 6751.0)])]);
		let sizes: Vec<_> = zones
			.iter()
			.map(|z| (z.x, z.y, z.width, z.height))
			.collect();
		assert_eq!(sizes, [(10977, 6747, 512, 8), (11489, 6747, 120, 8)]);
	}

	#[test]
	fn a_vertical_run_is_a_rectangle_one_width_across_with_half_the_width_before_the_line() {
		let zones = nav_zones(&[street("V", 5, &[(100.0, 90.0), (100.0, 50.0)])]);
		assert_eq!(zones.len(), 1);
		assert_eq!(
			(zones[0].x, zones[0].y, zones[0].width, zones[0].height),
			(98, 50, 5, 40)
		);
	}

	#[test]
	fn coordinates_are_cut_so_a_slightly_crooked_segment_is_straight() {
		// E23: the segment (5224.5, 5536.5) to (5224, 5609.5) is a rectangle, not a polyline.
		let zones = nav_zones(&[street("S", 5, &[(5224.5, 5536.5), (5224.0, 5609.5)])]);
		assert_eq!(zones.len(), 1);
		assert!(zones[0].is_rectangle());
	}

	#[test]
	fn crooked_segments_become_one_polyline_that_lists_each_segments_ends() {
		let zones = nav_zones(&[street(
			"B",
			6,
			&[(0.0, 0.0), (10.0, 7.0), (20.0, 9.0), (28.0, 16.0)],
		)]);
		assert_eq!(zones.len(), 1);
		assert_eq!(zones[0].point_value_count(), 12);
		assert!(zones[0].has_bounds());
	}

	#[test]
	fn a_bend_spanning_more_than_512_squares_starts_a_new_polyline_at_its_last_point() {
		let points = [(0.0, 0.0), (300.0, 100.0), (600.0, 200.0), (650.0, 260.0)];
		let zones = nav_zones(&[street("L", 4, &points)]);
		let counts: Vec<_> = zones.iter().map(Zone::point_value_count).collect();
		assert_eq!(counts, [4, 8]);
	}

	#[test]
	fn railroads_and_branch_lines_make_no_zones_and_degenerate_streets_make_none() {
		let line = [(0.0, 0.0), (50.0, 0.0)];
		assert!(nav_zones(&[street("Southern Railroad (A - B)", 4, &line)]).is_empty());
		assert!(nav_zones(&[street("Old Branch Line", 3, &line)]).is_empty());
		assert!(nav_zones(&[street("Dot", 3, &[(5.0, 5.0)])]).is_empty());
		assert!(nav_zones(&[street("Same", 3, &[(5.0, 5.0), (5.0, 5.0)])]).is_empty());
	}
}
