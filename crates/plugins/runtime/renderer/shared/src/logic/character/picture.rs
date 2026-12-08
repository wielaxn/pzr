//! The pictures of the placeholder body: one colour picture and one depth picture for each of the eight facings.

use std::sync::Arc;

use crate::scene::Facing;
use crate::sprites::SpriteImage;

use super::depth::depth_grey_of_rows;
use super::mark::{FacingMark, facing_mark};
use super::shape::{BODY_HEIGHT_PIXELS, BODY_WIDTH_PIXELS, coverage, rows_above_feet};

/// The colour of the capsule (a plain blue-green that no tile of the world has).
const BODY_COLOUR: [f32; 3] = [66.0, 158.0, 204.0];
/// The colour of the facing mark.
const MARK_COLOUR: [f32; 3] = [22.0, 22.0, 34.0];
/// The light comes from the left: the left edge is this much brighter than the middle, the right edge this much darker.
const SHADE_LEFT: f32 = 1.2;
const SHADE_RIGHT: f32 = 0.8;
/// The sprite name of a facing's picture; the atlas keeps one entry per name.
const NAME_PREFIX: &str = "pzr_placeholder_character_";

/// The sprite name of the picture of a facing.
pub fn picture_name(facing: Facing) -> String {
	format!("{NAME_PREFIX}{}", facing.letters())
}

/// The eight pictures, made once.
pub struct PlaceholderPictures {
	pictures: [(Facing, Arc<SpriteImage>); 8],
}

impl PlaceholderPictures {
	/// Draws the eight pictures.
	pub fn new() -> PlaceholderPictures {
		let make = |facing| (facing, Arc::new(draw_picture(facing)));
		PlaceholderPictures {
			pictures: [
				make(Facing::North),
				make(Facing::NorthEast),
				make(Facing::East),
				make(Facing::SouthEast),
				make(Facing::South),
				make(Facing::SouthWest),
				make(Facing::West),
				make(Facing::NorthWest),
			],
		}
	}

	/// The picture of a facing.
	pub fn of(
		&self,
		facing: Facing,
	) -> Arc<SpriteImage> {
		let (_, image) = self
			.pictures
			.iter()
			.find(|(have, _)| *have == facing)
			.expect("a picture is made for each of the eight facings");
		image.clone()
	}
}

impl Default for PlaceholderPictures {
	fn default() -> Self {
		PlaceholderPictures::new()
	}
}

fn draw_picture(facing: Facing) -> SpriteImage {
	let mark = facing_mark(facing);
	let pixels = (BODY_WIDTH_PIXELS * BODY_HEIGHT_PIXELS) as usize;
	let mut rgba = Vec::with_capacity(pixels * 4);
	let mut depth = Vec::with_capacity(pixels);
	for row in 0..BODY_HEIGHT_PIXELS {
		for column in 0..BODY_WIDTH_PIXELS {
			let pixel = pixel_of(column, row, &mark);
			rgba.extend_from_slice(&pixel);
			depth.push(if pixel[3] == 0 {
				0
			} else {
				depth_grey_of_rows(rows_above_feet(row))
			});
		}
	}
	SpriteImage {
		name: picture_name(facing),
		width: BODY_WIDTH_PIXELS,
		height: BODY_HEIGHT_PIXELS,
		offset: (0, 0),
		frame: (BODY_WIDTH_PIXELS as i32, BODY_HEIGHT_PIXELS as i32),
		rgba,
		depth: Some(depth),
		drawn_at_zero: Vec::new(),
	}
}

/// The straight-alpha colour of one pixel: the body, shaded from the left, with the mark over it.
fn pixel_of(
	column: u32,
	row: u32,
	mark: &FacingMark,
) -> [u8; 4] {
	let body = coverage(column, row);
	if body <= 0.0 {
		return [0; 4];
	}
	let across = (column as f32 + 0.5) / BODY_WIDTH_PIXELS as f32;
	let shade = SHADE_LEFT + (SHADE_RIGHT - SHADE_LEFT) * across;
	let mark_share = mark.coverage(column, row);
	let colour: Vec<u8> = (0..3)
		.map(|channel| {
			let lit = (BODY_COLOUR[channel] * shade).min(255.0);
			(lit + (MARK_COLOUR[channel] - lit) * mark_share).round() as u8
		})
		.collect();
	[colour[0], colour[1], colour[2], (body * 255.0).round() as u8]
}

#[cfg(test)]
mod tests {
	use super::*;

	fn alpha_at(
		image: &SpriteImage,
		column: u32,
		row: u32,
	) -> u8 {
		image.rgba[((row * image.width + column) * 4 + 3) as usize]
	}

	fn colour_at(
		image: &SpriteImage,
		column: u32,
		row: u32,
	) -> [u8; 3] {
		let at = ((row * image.width + column) * 4) as usize;
		[image.rgba[at], image.rgba[at + 1], image.rgba[at + 2]]
	}

	#[test]
	fn each_facing_has_its_own_picture_of_the_body_size() {
		let pictures = PlaceholderPictures::new();
		let east = pictures.of(Facing::East);
		assert_eq!((east.width, east.height), (42, 109));
		assert_ne!(east.name, pictures.of(Facing::West).name);
		assert_ne!(east.rgba, pictures.of(Facing::West).rgba);
	}

	#[test]
	fn the_mark_is_much_darker_than_the_body() {
		let image = PlaceholderPictures::new().of(Facing::South);
		let mark = facing_mark(Facing::South);
		let (column, row) = (mark.centre.0 as u32, mark.centre.1 as u32);
		let on_mark = colour_at(&image, column, row);
		let on_body = colour_at(&image, 21, 60);
		let brightness = |c: [u8; 3]| u32::from(c[0]) + u32::from(c[1]) + u32::from(c[2]);
		assert!(brightness(on_body) > brightness(on_mark) + 200, "{on_body:?} against {on_mark:?}");
	}

	#[test]
	fn the_depth_picture_rises_toward_the_head_and_is_empty_outside_the_body() {
		let image = PlaceholderPictures::new().of(Facing::East);
		let depth = image.depth.as_ref().expect("the capsule has a depth picture");
		let at = |column: u32, row: u32| depth[(row * image.width + column) as usize];
		assert_eq!(at(0, 0), 0, "the corner is not drawn");
		assert_eq!(alpha_at(&image, 0, 0), 0);
		assert!(
			at(21, 5) < at(21, 100),
			"the head is nearer than the feet: a smaller grey is nearer"
		);
		assert_eq!(at(21, 108), depth_grey_of_rows(5));
	}
}
