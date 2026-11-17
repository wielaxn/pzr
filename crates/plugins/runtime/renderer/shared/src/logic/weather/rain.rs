//! The rain layer (spec weather-draw.md WD2, WD3, WD5, WD6): a tile of 512 by 512 pixels holding 1,024 streaks, each 1 pixel wide and 5 to
//! 11 long, repeated over the picture.

use super::channels::WeatherView;
use super::draw::{ParticleQuad, WeatherSprite};
use super::random::WeatherRandom;
use super::slant::particle_angle_degrees;
use super::tiling::{tile_origins, touches_picture};

pub const RAIN_TILE: f32 = 512.0;
pub const RAIN_STREAKS: usize = 1024;
const LIFE_SHORTEST: f32 = 20.0;
const LIFE_SPAN: u32 = 40;
const FADE_IN_PER_UPDATE: f32 = 0.035;
const BASE_ALPHA_LOW: f32 = 0.5;
const BASE_ALPHA_HIGH: f32 = 0.8;
const ALPHA_SCALE: f32 = 0.55;
const INDOORS_ALPHA: f32 = 0.5;
const OFFSET_DEGREES: f32 = 3.0;
const SHORTEST: f32 = 5.0;
const LENGTH_SPAN: u32 = 7;
const SPEED_LOWEST: f32 = 7.0;
const SPEED_SPAN: u32 = 5;
const SPEED_PER_WIND: f32 = 0.1;
/// A streak's visibility moves this far per update toward 1 (shown) or 0 (hidden).
pub const SHOWN_STEP: f32 = 0.1;

#[derive(Debug, Clone)]
struct Streak {
	x: f32,
	y: f32,
	length: f32,
	speed: f32,
	alpha: f32,
	colour: [f32; 3],
	offset_degrees: f32,
	life_left: f32,
	fade_in: f32,
	shown: f32,
}

impl Streak {
	fn born(random: &mut WeatherRandom) -> Streak {
		let mut streak = Streak {
			x: 0.0,
			y: 0.0,
			length: 0.0,
			speed: 0.0,
			alpha: 0.0,
			colour: [0.0; 3],
			offset_degrees: 0.0,
			life_left: 0.0,
			fade_in: 1.0,
			shown: 0.0,
		};
		streak.respawn(random);
		streak.life_left = random.between(0.0, LIFE_SHORTEST + LIFE_SPAN as f32);
		streak.fade_in = 1.0;
		streak
	}

	fn respawn(
		&mut self,
		random: &mut WeatherRandom,
	) {
		self.x = random.between(0.0, RAIN_TILE);
		self.y = random.between(0.0, RAIN_TILE);
		self.length = SHORTEST + random.below(LENGTH_SPAN) as f32;
		self.speed = SPEED_LOWEST + random.below(SPEED_SPAN) as f32;
		self.alpha = random.between(BASE_ALPHA_LOW, BASE_ALPHA_HIGH);
		self.colour =
			[random.between(0.75, 0.8), random.between(0.85, 0.9), random.between(0.95, 1.0)];
		self.offset_degrees = random.between(-OFFSET_DEGREES, OFFSET_DEGREES);
		self.life_left = LIFE_SHORTEST + random.below(LIFE_SPAN) as f32;
		self.fade_in = 0.0;
	}
}

/// What one update of the rain layer reads.
#[derive(Debug, Clone, Copy)]
pub struct RainUpdate {
	pub delta: f32,
	pub layer_angle: f32,
	pub gust_squared: f32,
	pub wind_speed: f32,
	pub speed_multiplier: f32,
	/// How many streaks are shown, from the first.
	pub shown_count: usize,
}

/// The 1,024 streaks of the rain tile.
#[derive(Debug, Clone)]
pub struct RainTile {
	streaks: Vec<Streak>,
}

impl RainTile {
	pub fn new(random: &mut WeatherRandom) -> RainTile {
		RainTile {
			streaks: (0..RAIN_STREAKS).map(|_| Streak::born(random)).collect(),
		}
	}

	pub fn update(
		&mut self,
		update: &RainUpdate,
		random: &mut WeatherRandom,
	) {
		for (index, streak) in self.streaks.iter_mut().enumerate() {
			let target = if index < update.shown_count {
				1.0
			} else {
				0.0
			};
			streak.shown =
				super::steps::step_toward(streak.shown, target, SHOWN_STEP * update.delta);
			streak.fade_in = (streak.fade_in + FADE_IN_PER_UPDATE * update.delta).min(1.0);
			let angle = particle_angle_degrees(
				update.layer_angle,
				streak.offset_degrees,
				update.gust_squared,
			)
			.to_radians();
			let travel = streak.speed
				* (1.0 + SPEED_PER_WIND * update.wind_speed)
				* update.delta
				* update.speed_multiplier;
			streak.x = (streak.x + angle.cos() * travel).rem_euclid(RAIN_TILE);
			streak.y = (streak.y + angle.sin() * travel).rem_euclid(RAIN_TILE);
			streak.life_left -= update.delta;
			if streak.life_left <= 0.0 {
				streak.respawn(random);
			}
		}
	}

	/// The streaks of the picture, with the layer's angle and the zoom's lengthening.
	// the factors are the layer's own numbers, handed over one by one as the other layers' quad makers take them
	#[allow(clippy::too_many_arguments)]
	pub fn quads(
		&self,
		view: &WeatherView,
		layer_angle: f32,
		gust_squared: f32,
		length_factor: f32,
		indoors_factor: f32,
		alpha_factor: f32,
		out: &mut Vec<ParticleQuad>,
	) {
		let indoors = 1.0 - (1.0 - INDOORS_ALPHA) * (1.0 - indoors_factor);
		for (origin_x, origin_y) in tile_origins(view, RAIN_TILE, RAIN_TILE) {
			for streak in &self.streaks {
				let alpha = streak.alpha
					* ALPHA_SCALE
					* alpha_factor
					* indoors
					* streak.fade_in
					* streak.shown;
				if alpha <= 0.0 {
					continue;
				}
				let angle =
					particle_angle_degrees(layer_angle, streak.offset_degrees, gust_squared)
						.to_radians();
				let axis = [angle.cos(), angle.sin()];
				let length = streak.length * length_factor;
				let centre = [
					origin_x + streak.x + axis[0] * length * 0.5,
					origin_y + streak.y + axis[1] * length * 0.5,
				];
				if !touches_picture(view, centre, length) {
					continue;
				}
				out.push(ParticleQuad {
					centre,
					half: [length * 0.5, 0.5],
					axis,
					sprite: WeatherSprite::White,
					colour: [streak.colour[0], streak.colour[1], streak.colour[2], alpha],
				});
			}
		}
	}
}
