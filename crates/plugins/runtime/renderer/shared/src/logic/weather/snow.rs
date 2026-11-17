//! The snow layer (spec weather-draw.md WD2, WD3, WD5, WD6): a tile of 512 by 512 pixels holding 1,024 flakes of the three snow textures.

use super::channels::WeatherView;
use super::draw::{ParticleQuad, WeatherSprite};
use super::random::WeatherRandom;
use super::slant::particle_angle_degrees;
use super::tiling::{tile_origins, touches_picture};

pub const SNOW_TILE: f32 = 512.0;
pub const SNOW_FLAKES: usize = 1024;
/// The sizes of `snow_1` to `snow_3` in pixels.
pub const FLAKE_SIZES: [(f32, f32); 3] = [(5.0, 5.0), (7.0, 6.0), (9.0, 8.0)];
/// A flake stays where it is, fading in, for this many updates of its life before it moves.
const STILL_UPDATES: f32 = 80.0;
const LIFE_SHORTEST: f32 = 80.0;
const LIFE_EXTRA_LOW: f32 = 60.0;
const LIFE_EXTRA_HIGH: f32 = 500.0;
const FADE_IN_PER_UPDATE: f32 = 0.05;
const ALPHA_LOW: f32 = 0.25;
const ALPHA_HIGH: f32 = 0.6;
const ALPHA_SCALE: f32 = 0.7;
const OFFSET_DEGREES: f32 = 15.0;
const SPEED_LOW: f32 = 1.0;
const SPEED_HIGH: f32 = 2.0;

#[derive(Debug, Clone)]
struct Flake {
	x: f32,
	y: f32,
	sprite: u8,
	speed: f32,
	alpha: f32,
	offset_degrees: f32,
	age: f32,
	life: f32,
	fade_in: f32,
	shown: f32,
}

impl Flake {
	fn born(random: &mut WeatherRandom) -> Flake {
		let mut flake = Flake {
			x: 0.0,
			y: 0.0,
			sprite: 0,
			speed: 0.0,
			alpha: 0.0,
			offset_degrees: 0.0,
			age: 0.0,
			life: 0.0,
			fade_in: 0.0,
			shown: 0.0,
		};
		flake.respawn(random);
		flake.age = random.between(0.0, flake.life);
		flake.fade_in = 1.0;
		flake
	}

	fn respawn(
		&mut self,
		random: &mut WeatherRandom,
	) {
		self.x = random.between(0.0, SNOW_TILE);
		self.y = random.between(0.0, SNOW_TILE);
		self.sprite = random.below(FLAKE_SIZES.len() as u32) as u8;
		self.speed = random.between(SPEED_LOW, SPEED_HIGH);
		self.alpha = random.between(ALPHA_LOW, ALPHA_HIGH);
		self.offset_degrees = random.between(-OFFSET_DEGREES, OFFSET_DEGREES);
		self.life = LIFE_SHORTEST + random.between(LIFE_EXTRA_LOW, LIFE_EXTRA_HIGH);
		self.age = 0.0;
		self.fade_in = 0.0;
	}
}

/// What one update of the snow layer reads.
#[derive(Debug, Clone, Copy)]
pub struct SnowUpdate {
	pub delta: f32,
	pub layer_angle: f32,
	pub gust_squared: f32,
	pub wind_speed: f32,
	pub speed_multiplier: f32,
	pub shown_count: usize,
}

/// The 1,024 flakes of the snow tile.
#[derive(Debug, Clone)]
pub struct SnowTile {
	flakes: Vec<Flake>,
}

impl SnowTile {
	pub fn new(random: &mut WeatherRandom) -> SnowTile {
		SnowTile {
			flakes: (0..SNOW_FLAKES).map(|_| Flake::born(random)).collect(),
		}
	}

	pub fn update(
		&mut self,
		update: &SnowUpdate,
		random: &mut WeatherRandom,
	) {
		for (index, flake) in self.flakes.iter_mut().enumerate() {
			let target = if index < update.shown_count {
				1.0
			} else {
				0.0
			};
			flake.shown = super::steps::step_toward(
				flake.shown,
				target,
				super::rain::SHOWN_STEP * update.delta,
			);
			flake.fade_in = (flake.fade_in + FADE_IN_PER_UPDATE * update.delta).min(1.0);
			flake.age += update.delta;
			if flake.age >= STILL_UPDATES {
				let angle = particle_angle_degrees(
					update.layer_angle,
					flake.offset_degrees,
					update.gust_squared,
				)
				.to_radians();
				let travel =
					flake.speed * update.wind_speed * update.delta * update.speed_multiplier;
				flake.x = (flake.x + angle.cos() * travel).rem_euclid(SNOW_TILE);
				flake.y = (flake.y + angle.sin() * travel).rem_euclid(SNOW_TILE);
			}
			if flake.age >= flake.life {
				flake.respawn(random);
			}
		}
	}

	/// The flakes of the picture, each `size_factor` times its texture.
	pub fn quads(
		&self,
		view: &WeatherView,
		wind: f32,
		size_factor: f32,
		out: &mut Vec<ParticleQuad>,
	) {
		let alpha_factor = (1.0 - 0.2 * wind) * ALPHA_SCALE;
		for (origin_x, origin_y) in tile_origins(view, SNOW_TILE, SNOW_TILE) {
			for flake in &self.flakes {
				let alpha = flake.alpha * alpha_factor * flake.fade_in * flake.shown;
				if alpha <= 0.0 {
					continue;
				}
				let (width, height) = FLAKE_SIZES[usize::from(flake.sprite)];
				let half = [width * size_factor * 0.5, height * size_factor * 0.5];
				// a flake sits on whole pixels, so a texel is a pixel and the flake is as sharp as its picture
				let centre = [
					(origin_x + flake.x).round() + half[0],
					(origin_y + flake.y).round() + half[1],
				];
				if !touches_picture(view, centre, half[0].max(half[1])) {
					continue;
				}
				out.push(ParticleQuad {
					centre,
					half,
					axis: [1.0, 0.0],
					sprite: WeatherSprite::Snow(flake.sprite),
					colour: [1.0, 1.0, 1.0, alpha],
				});
			}
		}
	}
}
