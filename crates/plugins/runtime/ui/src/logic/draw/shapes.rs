//! Lines, polygons and rotated textures (spec/ui/drawing.md D22 to D24).

use pz_assets::ResolvedTexture;

use super::colour::colour_bytes;
use super::quad_builder::{Texel, corner_quad};
use crate::types::element_place::ElementPlace;
use crate::types::quad::Quad;
use crate::types::tint::Tint;

/// `DrawLine(tex, x1, y1, x2, y2, thickness, ...)` (D22): the end points are cut as in D2 and the line is a quadrilateral, not a rectangle: for
/// a line that runs down-right or up-left (axis-parallel ones too) each end point is displaced by `(+t, -t)` and `(-t, +t)`, for one that runs
/// down-left or up-right by `(-t, -t)` and `(+t, +t)`. The thickness is a half width in each diagonal direction. A texture, when given, is
/// stretched over the quad.
pub fn draw_line(
	place: &ElementPlace,
	texture: Option<&ResolvedTexture>,
	ends: [(f64, f64); 2],
	thickness: f64,
	tint: Tint,
) -> Option<Quad> {
	if !place.visible {
		return None;
	}
	let colour = colour_bytes(tint)?;
	let (first, second) =
		(place.cut_point(ends[0].0, ends[0].1), place.cut_point(ends[1].0, ends[1].1));
	let t = thickness as f32;
	let runs_together = (second.0 >= first.0 && second.1 >= first.1)
		|| (second.0 <= first.0 && second.1 <= first.1);
	let (one, other) = if runs_together {
		((t, -t), (-t, t))
	} else {
		((-t, -t), (t, t))
	};
	let corner = |point: (i32, i32), by: (f32, f32)| [point.0 as f32 + by.0, point.1 as f32 + by.1];
	Some(corner_quad(
		[corner(first, one), corner(second, one), corner(second, other), corner(first, other)],
		colour,
		texture.map(|texture| Texel::whole(&texture.region)),
	))
}

/// `DrawPolygon(tex, x1, y1, ..., x4, y4, ...)` (D23): the four points at the point plus the element's absolute position plus its scroll (floats,
/// not cut, no visibility check, no skip), joined in order. A texture maps corner to corner.
pub fn draw_polygon(
	place: &ElementPlace,
	texture: Option<&ResolvedTexture>,
	points: [(f64, f64); 4],
	tint: Tint,
) -> Option<Quad> {
	let colour = colour_bytes(tint)?;
	let corner = |(x, y): (f64, f64)| {
		let (x, y) = place.exact_point(x, y);
		[x as f32, y as f32]
	};
	Some(corner_quad(
		points.map(corner),
		colour,
		texture.map(|texture| Texel::whole(&texture.region)),
	))
}

/// `DrawTextureAngle(tex, centerX, centerY, angle, ...)` (D24): the trimmed image rotated about the centre plus the element's absolute position
/// (**not** its scroll). The half sizes are the trimmed size divided by 2 with integer division, so an odd-sized texture comes out a pixel
/// smaller; a positive angle turns it clockwise on the screen; the corners are floats, and the offsets are ignored.
pub fn draw_texture_angle(
	place: &ElementPlace,
	texture: &ResolvedTexture,
	centre: (f64, f64),
	degrees: f64,
	tint: Tint,
) -> Option<Quad> {
	if !place.visible {
		return None;
	}
	let colour = colour_bytes(tint)?;
	let (centre_x, centre_y) = place.without_scroll(centre.0, centre.1);
	let (half_width, half_height) =
		(f64::from(texture.size.width / 2), f64::from(texture.size.height / 2));
	let (sin, cos) = degrees.to_radians().sin_cos();
	let corner = |dx: f64, dy: f64| {
		[(centre_x + dx * cos - dy * sin) as f32, (centre_y + dx * sin + dy * cos) as f32]
	};
	Some(corner_quad(
		[
			corner(-half_width, -half_height),
			corner(half_width, -half_height),
			corner(half_width, half_height),
			corner(-half_width, half_height),
		],
		colour,
		Some(Texel::whole(&texture.region)),
	))
}

#[cfg(test)]
mod tests {
	use super::super::test_texture::axe;
	use super::*;

	/// D22 as measured: the line (20,20)-(120,20) of thickness 1 is the quad whose rows 19 and 20 are sheared by one pixel at each end.
	#[test]
	fn a_horizontal_line_is_a_sheared_band() {
		let quad = draw_line(
			&ElementPlace::WINDOW,
			None,
			[(20.0, 20.0), (120.0, 20.0)],
			1.0,
			Tint::white(1.0),
		)
		.unwrap();
		assert_eq!(quad.corners, [[21.0, 19.0], [121.0, 19.0], [119.0, 21.0], [19.0, 21.0]]);
	}

	#[test]
	fn a_line_running_down_left_is_displaced_the_other_diagonal() {
		let quad = draw_line(
			&ElementPlace::WINDOW,
			None,
			[(50.0, 20.0), (20.0, 50.0)],
			2.0,
			Tint::white(1.0),
		)
		.unwrap();
		assert_eq!(quad.corners[0], [48.0, 18.0]);
		assert_eq!(quad.corners[3], [52.0, 22.0]);
	}

	/// D23 as measured: the polygon takes the element's position and scroll and keeps the fractions.
	#[test]
	fn a_polygon_adds_the_element_and_its_scroll_without_a_cut() {
		let place = ElementPlace {
			x: 300,
			y: 200,
			scroll_x: -40.0,
			scroll_y: -30.0,
			visible: true,
		};
		let points = [(120.0, 20.5), (184.0, 20.0), (184.0, 84.0), (120.0, 84.0)];
		let quad = draw_polygon(&place, None, points, Tint::white(1.0)).unwrap();
		assert_eq!(quad.corners[0], [380.0, 190.5]);
	}

	/// D24 as measured: the quad of a 31 by 31 texture is 30 by 30 about the centre; 180 degrees turns it over.
	#[test]
	fn a_rotated_texture_has_integer_halves_and_turns_clockwise() {
		let upright =
			draw_texture_angle(&ElementPlace::WINDOW, &axe(), (250.0, 50.0), 0.0, Tint::white(1.0))
				.unwrap();
		assert_eq!(upright.corners[0], [235.0, 35.0]);
		assert_eq!(upright.corners[2], [265.0, 65.0]);
		let quarter = draw_texture_angle(
			&ElementPlace::WINDOW,
			&axe(),
			(250.0, 50.0),
			90.0,
			Tint::white(1.0),
		)
		.unwrap();
		// The top-left corner (-15, -15) turned clockwise by 90 degrees on a y-down screen lands at the top-right (+15, -15).
		assert!(
			(quarter.corners[0][0] - 265.0).abs() < 1e-4
				&& (quarter.corners[0][1] - 35.0).abs() < 1e-4
		);
	}

	/// D24: the element's scroll is not added.
	#[test]
	fn a_rotated_texture_ignores_the_scroll() {
		let place = ElementPlace {
			scroll_x: -40.0,
			..ElementPlace::WINDOW
		};
		let quad =
			draw_texture_angle(&place, &axe(), (250.0, 50.0), 0.0, Tint::white(1.0)).unwrap();
		assert_eq!(quad.corners[0], [235.0, 35.0]);
	}
}
