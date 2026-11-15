//! The look of a piece of clothing as an item: its base texture, texture choice and tint, drawn when the item is made (spec: data/clothing-outfits.md
//! O5, O10; sim/inventory-engine.md CR7, measured on 200 new T-shirts: one base texture and no choice, every tint different, each channel from 0.106
//! to 0.894 with mean 0.47, which agrees with the colour of O10 with the option `NoBlackClothes` on).

use pz_core::WorldRng;

use crate::logic::clothing_looks::ClothingLook;

/// O5: the position kept for an empty list of textures.
const NO_TEXTURE: i32 = -1;
/// The tint of an item that takes no random tint.
const WHITE: [f32; 3] = [1.0, 1.0, 1.0];
/// The channels of a tint are multiples of 1/255 (O10).
const CHANNEL_STEPS: f32 = 255.0;
/// O10: saturation of a drawn tint is below this, brightness from the first to the second limit (the option `NoBlackClothes`, on by default, is not
/// read here yet).
const MAX_SATURATION: f64 = 0.6;
// pzr:dev D260 brightness limit of the option NoBlackClothes on, whatever the option says: the option is not read here yet
const MIN_BRIGHTNESS: f64 = 0.2;
const MAX_BRIGHTNESS: f64 = 0.9;

/// The look of one clothing item.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItemVisual {
	base_texture: i32,
	texture_choice: i32,
	tint: [f32; 3],
}

impl ItemVisual {
	/// The look of a new item of a clothing file: a texture position drawn from each list, a random tint when the file allows it.
	pub(super) fn draw(
		look: &ClothingLook,
		rng: &mut WorldRng,
	) -> ItemVisual {
		ItemVisual {
			base_texture: draw_position(look.base_texture_count, rng),
			texture_choice: draw_position(look.texture_choice_count, rng),
			tint: if look.allow_random_tint {
				random_tint(rng)
			} else {
				WHITE
			},
		}
	}

	/// `getBaseTexture`.
	pub fn base_texture(&self) -> i32 {
		self.base_texture
	}

	/// `getTextureChoice`.
	pub fn texture_choice(&self) -> i32 {
		self.texture_choice
	}

	/// `getTint`: red, green and blue from 0 to 1.
	pub fn tint(&self) -> [f32; 3] {
		self.tint
	}

	/// `setBaseTexture`.
	pub fn set_base_texture(
		&mut self,
		position: i32,
	) {
		self.base_texture = position;
	}

	/// `setTextureChoice`.
	pub fn set_texture_choice(
		&mut self,
		position: i32,
	) {
		self.texture_choice = position;
	}

	/// `setTint`.
	pub fn set_tint(
		&mut self,
		tint: [f32; 3],
	) {
		self.tint = tint;
	}
}

/// O5: a position in a list drawn with equal chance, -1 for an empty list.
fn draw_position(
	count: usize,
	rng: &mut WorldRng,
) -> i32 {
	if count == 0 {
		return NO_TEXTURE;
	}
	rng.below(count as u64) as i32
}

/// O10: a random colour: hue from 0 to 1, saturation below [`MAX_SATURATION`], brightness between the two limits, channels in steps of 1/255.
fn random_tint(rng: &mut WorldRng) -> [f32; 3] {
	let hue = rng.unit_f64();
	let saturation = rng.unit_f64() * MAX_SATURATION;
	let brightness = MIN_BRIGHTNESS + rng.unit_f64() * (MAX_BRIGHTNESS - MIN_BRIGHTNESS);
	hsb_to_rgb(hue, saturation, brightness).map(round_to_step)
}

fn round_to_step(channel: f64) -> f32 {
	((channel as f32) * CHANNEL_STEPS).round() / CHANNEL_STEPS
}

/// The standard hue, saturation, brightness to red, green, blue conversion, each from 0 to 1.
fn hsb_to_rgb(
	hue: f64,
	saturation: f64,
	brightness: f64,
) -> [f64; 3] {
	let sector = (hue * 6.0).floor();
	let fraction = hue * 6.0 - sector;
	let low = brightness * (1.0 - saturation);
	let falling = brightness * (1.0 - saturation * fraction);
	let rising = brightness * (1.0 - saturation * (1.0 - fraction));
	match sector as i32 % 6 {
		0 => [brightness, rising, low],
		1 => [falling, brightness, low],
		2 => [low, brightness, rising],
		3 => [low, falling, brightness],
		4 => [rising, low, brightness],
		_ => [brightness, low, falling],
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn tshirt_look() -> ClothingLook {
		ClothingLook {
			allow_random_tint: true,
			base_texture_count: 1,
			texture_choice_count: 0,
			base_textures: vec!["Tshirt_White".to_owned()],
			texture_choices: Vec::new(),
			has_model: false,
			has_attach_bone: false,
		}
	}

	#[test]
	fn a_look_with_one_base_texture_and_no_choice_keeps_zero_and_minus_one() {
		let visual = ItemVisual::draw(&tshirt_look(), &mut WorldRng::from_seed(3));
		assert_eq!((visual.base_texture(), visual.texture_choice()), (0, -1));
	}

	#[test]
	fn tints_differ_and_stay_between_the_brightness_limits() {
		let mut rng = WorldRng::from_seed(5);
		let tints: Vec<[f32; 3]> =
			(0..200).map(|_| ItemVisual::draw(&tshirt_look(), &mut rng).tint()).collect();
		let distinct: std::collections::HashSet<[u32; 3]> =
			tints.iter().map(|t| t.map(f32::to_bits)).collect();
		assert!(distinct.len() >= 190);
		let brightest = tints.iter().flatten().copied().fold(0.0_f32, f32::max);
		let darkest = tints.iter().flatten().copied().fold(1.0_f32, f32::min);
		let darkest_possible = MIN_BRIGHTNESS * (1.0 - MAX_SATURATION);
		assert!(brightest <= 0.9 + 1.0 / 255.0);
		assert!(f64::from(darkest) >= darkest_possible - 1.0 / 255.0);
	}

	#[test]
	fn a_look_that_takes_no_tint_is_white() {
		let look = ClothingLook {
			allow_random_tint: false,
			..tshirt_look()
		};
		assert_eq!(ItemVisual::draw(&look, &mut WorldRng::from_seed(1)).tint(), WHITE);
	}
}
