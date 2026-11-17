//! The pictures the weather layers draw with, read from the install (class A data): the cloud sprites, the snow flakes and the one white
//! pixel of the pack `WeatherFx`, and the noise picture of the fog. Made into one atlas the GPU view uploads.

use std::path::Path;

use pz_assets::{PackFile, RgbaImage, decode_png, sub_texture_pixels};

use super::draw::WeatherSprite;

const PACK_PATH: &str = "media/texturepacks/WeatherFx.pack";
const FOG_NOISE_PATH: &str = "media/textures/weather/fognew/fog_noise.png";
const ATLAS_SIZE: (u32, u32) = (2048, 512);
const CLOUD_CELL: (u32, u32) = (512, 256);
const CLOUD_COLUMNS: u32 = 3;
const SMALL_SPRITES_X: u32 = 1536;
const SMALL_SPRITE_GAP: u32 = 2;

/// A sprite's rectangle in the atlas, in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AtlasRect {
	pub x: u32,
	pub y: u32,
	pub width: u32,
	pub height: u32,
}

/// The weather atlas and the fog noise.
pub struct WeatherTextures {
	pub atlas: RgbaImage,
	pub fog_noise: RgbaImage,
	rects: Vec<(WeatherSprite, AtlasRect)>,
}

impl WeatherTextures {
	/// Reads the textures from an install.
	pub fn load(install: &Path) -> Result<WeatherTextures, String> {
		let pack = PackFile::open(&install.join(PACK_PATH)).map_err(|e| e.to_string())?;
		let mut atlas = RgbaImage {
			width: ATLAS_SIZE.0,
			height: ATLAS_SIZE.1,
			pixels: vec![0; (ATLAS_SIZE.0 * ATLAS_SIZE.1 * 4) as usize],
		};
		let mut rects = Vec::new();
		let mut next_small_y = 0;
		for (page_index, page) in pack.pages().iter().enumerate() {
			let image = decode_png(&pack.page_png(page_index).map_err(|e| e.to_string())?)
				.map_err(|e| e.to_string())?;
			for sub in &page.sub_textures {
				let Some(sprite) = sprite_named(&sub.name) else {
					continue;
				};
				let pixels = sub_texture_pixels(&image, sub).map_err(|e| e.to_string())?;
				let (width, height) = (sub.width as u32, sub.height as u32);
				let (x, y) = match sprite {
					WeatherSprite::Cloud(index) => cloud_cell(index),
					_ => {
						let place = (SMALL_SPRITES_X, next_small_y);
						next_small_y += height + SMALL_SPRITE_GAP;
						place
					}
				};
				copy_into(&mut atlas, (x, y), (width, height), &pixels);
				rects.push((
					sprite,
					AtlasRect {
						x,
						y,
						width,
						height,
					},
				));
			}
		}
		let noise_path = install.join(FOG_NOISE_PATH);
		let noise_bytes =
			std::fs::read(&noise_path).map_err(|e| format!("{}: {e}", noise_path.display()))?;
		Ok(WeatherTextures {
			atlas,
			fog_noise: decode_png(&noise_bytes).map_err(|e| e.to_string())?,
			rects,
		})
	}

	/// Where a sprite is in the atlas.
	pub fn rect_of(
		&self,
		sprite: WeatherSprite,
	) -> Option<AtlasRect> {
		self.rects.iter().find(|(known, _)| *known == sprite).map(|(_, rect)| *rect)
	}
}

fn sprite_named(name: &str) -> Option<WeatherSprite> {
	if name == "fogwhite" {
		return Some(WeatherSprite::White);
	}
	if let Some(number) = name.strip_prefix("clouds_") {
		return number.parse().ok().filter(|n| *n < 6).map(WeatherSprite::Cloud);
	}
	if let Some(number) = name.strip_prefix("snow_") {
		let number: u8 = number.parse().ok()?;
		return (1..=3).contains(&number).then(|| WeatherSprite::Snow(number - 1));
	}
	None
}

fn cloud_cell(index: u8) -> (u32, u32) {
	let index = u32::from(index);
	((index % CLOUD_COLUMNS) * CLOUD_CELL.0, (index / CLOUD_COLUMNS) * CLOUD_CELL.1)
}

fn copy_into(
	atlas: &mut RgbaImage,
	at: (u32, u32),
	size: (u32, u32),
	pixels: &[u8],
) {
	for row in 0..size.1 {
		let from = (row * size.0 * 4) as usize;
		let to = (((at.1 + row) * atlas.width + at.0) * 4) as usize;
		let length = (size.0 * 4) as usize;
		atlas.pixels[to..to + length].copy_from_slice(&pixels[from..from + length]);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn only_the_sprites_the_layers_use_are_named() {
		assert_eq!(sprite_named("snow_1"), Some(WeatherSprite::Snow(0)));
		assert_eq!(sprite_named("snow_0"), None);
		assert_eq!(sprite_named("clouds_5"), Some(WeatherSprite::Cloud(5)));
		assert_eq!(sprite_named("fogwhite"), Some(WeatherSprite::White));
		assert_eq!(sprite_named("fog_0"), None);
	}

	#[test]
	fn cloud_cells_fill_two_rows_of_three() {
		assert_eq!(cloud_cell(0), (0, 0));
		assert_eq!(cloud_cell(5), (1024, 256));
	}
}
