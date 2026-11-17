//! The cloud layer (spec weather-draw.md WD2, WD7a): 16 sprites of eight times their texture in a rectangle of 8,192 by 4,096 pixels, black
//! with an alpha that darkens the picture unevenly.

use super::channels::WeatherView;
use super::draw::{ParticleQuad, WeatherSprite};
use super::random::WeatherRandom;
use super::tiling::{tile_origins, touches_picture};

pub const CLOUD_RECT: (f32, f32) = (8192.0, 4096.0);
pub const CLOUD_SPRITES: usize = 16;
/// The six cloud textures are 512 by 256.
const TEXTURE_SIZE: (f32, f32) = (512.0, 256.0);
const SPRITE_SCALE: f32 = 8.0;
const SPEED_LOW: f32 = 0.01;
const SPEED_HIGH: f32 = 0.1;
const ALPHA_LOW: f32 = 0.25;
const ALPHA_HIGH: f32 = 0.75;
const ALPHA_SCALE: f32 = 0.3;

#[derive(Debug, Clone)]
struct Cloud {
	x: f32,
	y: f32,
	sprite: u8,
	speed: f32,
	alpha: f32,
}

/// The 16 cloud sprites.
#[derive(Debug, Clone)]
pub struct CloudLayer {
	clouds: Vec<Cloud>,
}

impl CloudLayer {
	pub fn new(random: &mut WeatherRandom) -> CloudLayer {
		let clouds = (0..CLOUD_SPRITES)
			.map(|_| Cloud {
				x: random.between(0.0, CLOUD_RECT.0),
				y: random.between(0.0, CLOUD_RECT.1),
				sprite: random.below(6) as u8,
				speed: random.between(SPEED_LOW, SPEED_HIGH),
				alpha: random.between(ALPHA_LOW, ALPHA_HIGH),
			})
			.collect();
		CloudLayer {
			clouds,
		}
	}

	/// Moves every sprite along the direction of the clouds' wind angle.
	pub fn update(
		&mut self,
		delta: f32,
		direction_degrees: f32,
		wind_speed: f32,
	) {
		let angle = direction_degrees.to_radians();
		for cloud in &mut self.clouds {
			let travel = cloud.speed * wind_speed * delta;
			cloud.x = (cloud.x + angle.cos() * travel).rem_euclid(CLOUD_RECT.0);
			cloud.y = (cloud.y + angle.sin() * travel).rem_euclid(CLOUD_RECT.1);
		}
	}

	/// The sprites of the picture, alpha times the cloud intensity and the outdoors factor.
	pub fn quads(
		&self,
		view: &WeatherView,
		cloud_intensity: f32,
		outdoors: f32,
		out: &mut Vec<ParticleQuad>,
	) {
		if cloud_intensity <= 0.0 {
			return;
		}
		let half = [TEXTURE_SIZE.0 * SPRITE_SCALE * 0.5, TEXTURE_SIZE.1 * SPRITE_SCALE * 0.5];
		for (origin_x, origin_y) in tile_origins(view, CLOUD_RECT.0, CLOUD_RECT.1) {
			for cloud in &self.clouds {
				let centre = [origin_x + cloud.x + half[0], origin_y + cloud.y + half[1]];
				if !touches_picture(view, centre, half[0].max(half[1])) {
					continue;
				}
				out.push(ParticleQuad {
					centre,
					half,
					axis: [1.0, 0.0],
					sprite: WeatherSprite::Cloud(cloud.sprite),
					colour: [0.0, 0.0, 0.0, cloud.alpha * cloud_intensity * ALPHA_SCALE * outdoors],
				});
			}
		}
	}
}

/// The direction the clouds move for the wind angle intensity, in degrees (spec WD7a).
pub fn cloud_direction_degrees(wind_angle: f32) -> f32 {
	if wind_angle >= 0.0 {
		if wind_angle < 0.5 {
			lerp(2.0 * wind_angle, 90.0, 0.0)
		} else {
			lerp(2.0 * (wind_angle - 0.5), 360.0, 270.0)
		}
	} else {
		lerp(wind_angle.abs(), 90.0, 270.0)
	}
}

fn lerp(
	t: f32,
	from: f32,
	to: f32,
) -> f32 {
	from + t * (to - from)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_clouds_move_down_with_no_wind_angle() {
		assert_eq!(cloud_direction_degrees(0.0), 90.0);
		assert_eq!(cloud_direction_degrees(-1.0), 270.0);
	}
}
