//! The colour of a marker pixel (spec render.aimring.colour.001, AR11): the opposite of the world picture's pixel, or white where that is a
//! mid grey, blended onto the screen at the marker's alpha.

type Colour = [f32; 3];

const MID_GREY: f32 = 0.5;
/// How close to mid grey (the distance of the three channels) a world pixel is when the marker turns white. spec: aim-ring AR11.
const NEAR_GREY_DISTANCE: f32 = 0.2;
const WHITE: Colour = [1.0, 1.0, 1.0];

/// The marker's own colour over a world pixel (channels 0 to 1).
pub fn marker_colour(world: Colour) -> Colour {
	if distance_from_mid_grey(world) < NEAR_GREY_DISTANCE {
		return WHITE;
	}
	world.map(|channel| 1.0 - channel)
}

fn distance_from_mid_grey(colour: Colour) -> f32 {
	colour.iter().map(|channel| (channel - MID_GREY).powi(2)).sum::<f32>().sqrt()
}

/// The screen pixel with the marker blended on at `alpha`.
pub fn blend_marker(
	screen: Colour,
	marker: Colour,
	alpha: f32,
) -> Colour {
	std::array::from_fn(|channel| (1.0 - alpha) * screen[channel] + alpha * marker[channel])
}

/// The pixel the screen shows where a marker pixel lies: the screen's colour after the final pass, the world pixel from before it.
pub fn marker_pixel(
	screen: Colour,
	world: Colour,
	alpha: f32,
) -> Colour {
	blend_marker(screen, marker_colour(world), alpha)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn close(
		a: Colour,
		b: Colour,
	) -> bool {
		a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-5)
	}

	#[test]
	fn mid_grey_and_near_grey_worlds_give_white() {
		assert_eq!(marker_colour([0.5, 0.5, 0.5]), WHITE);
		assert_eq!(marker_colour([0.6, 0.45, 0.5]), WHITE);
	}

	#[test]
	fn a_colourful_world_gives_its_inverse() {
		assert!(close(marker_colour([0.1, 0.5, 0.9]), [0.9, 0.5, 0.1]));
	}

	#[test]
	fn the_dark_and_the_bright_give_bright_and_dark() {
		assert_eq!(marker_colour([0.0, 0.0, 0.0]), WHITE.map(|_| 1.0));
		assert_eq!(marker_colour([1.0, 1.0, 1.0]), [0.0, 0.0, 0.0]);
	}

	#[test]
	fn half_way_blend_of_a_dark_screen_with_white_is_sixty_five_hundredths() {
		assert!(close(blend_marker([0.3, 0.3, 0.3], WHITE, 0.5), [0.65, 0.65, 0.65]));
	}

	#[test]
	fn the_marker_pixel_blends_the_screen_with_the_world_pixels_colour() {
		let pixel = marker_pixel([0.2, 0.2, 0.2], [0.1, 0.5, 0.9], 0.5);
		assert!(close(pixel, [0.55, 0.35, 0.15]));
	}
}
