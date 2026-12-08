//! The generated texture of the body. spec: render.models.materials.001 MM7 (skin, dirt and blood per part, cut by the visible parts) and MM8b
//! (garments without a mesh drawn over it). Source only in the spec: the order and the blend are as the spec states them (registry D113).

use super::blood_parts::BloodBodyPart;
use super::mask_pictures::{ComposerPictures, PartMasks};
use super::overlay_arithmetic::{LayerKind, layer_texel};
use super::picture_ops::{FloatPicture, MaskAlpha};

/// How much dirt and blood a blood body part carries, each from 0 to 1 (a value above 1 thickens a layer, spec MM9).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BloodAmount {
	pub part: BloodBodyPart,
	pub dirt: f32,
	pub blood: f32,
}

/// A garment without a mesh, ready to be drawn: its picture, tint, hue and the parts it covers.
#[derive(Debug, Clone)]
pub struct GarmentLayer {
	pub picture: FloatPicture,
	/// Red, green and blue factors (white for none).
	pub tint: [f32; 3],
	/// The hue turn, from -1 to 1 (0 for none).
	pub hue: f32,
	/// Where the garment is drawn: the union of the mask pictures of the parts it covers; `None` draws it wherever its picture is opaque.
	pub covers: Option<MaskAlpha>,
}

/// What the composer reads.
pub struct BodyTextureInputs<'a> {
	pub skin: &'a FloatPicture,
	pub amounts: &'a [BloodAmount],
	/// The union of the mask pictures of the visible parts: the skin is kept where it is opaque and is cut away elsewhere.
	pub visible: &'a MaskAlpha,
	pub garments: &'a [GarmentLayer],
}

/// MM7: the union of the mask pictures `<folder>/<name>.png` of the named parts; nothing kept for a part whose picture is missing.
pub fn union_of_part_masks(
	masks: &mut PartMasks,
	folder: &str,
	names: &[&str],
	size: (u32, u32),
) -> MaskAlpha {
	let mut union = MaskAlpha::empty(size.0, size.1);
	for name in names {
		if let Some(mask) = masks.part_mask(folder, name) {
			union.add(&mask.resampled(size.0, size.1));
		}
	}
	union
}

/// MM7, MM8b: the skin with each part's dirt then blood (in the order of the amounts), cut to the visible parts, then each garment's picture
/// through the parts it covers, tinted or hue shifted, over it.
// pzr:dev D113 the layer order and the blend of the body texture follow the spec's source-only rows; holes, patches and decals are not composed yet
pub fn compose_body_texture(
	pictures: &ComposerPictures,
	inputs: &BodyTextureInputs<'_>,
) -> FloatPicture {
	let mut texture = inputs.skin.clone();
	for amount in inputs.amounts {
		draw_layer(&mut texture, pictures, amount.part, LayerKind::Dirt, amount.dirt);
		draw_layer(&mut texture, pictures, amount.part, LayerKind::Blood, amount.blood);
	}
	texture.cut_by_mask(inputs.visible);
	for garment in inputs.garments {
		texture.draw_over(&garment_layer(garment, (texture.width, texture.height)));
	}
	texture
}

/// One dirt or blood layer of a part, at an intensity, over the texture. Nothing for an intensity of 0.
fn draw_layer(
	texture: &mut FloatPicture,
	pictures: &ComposerPictures,
	part: BloodBodyPart,
	kind: LayerKind,
	intensity: f32,
) {
	if intensity <= 0.0 {
		return;
	}
	let overlay = match kind {
		LayerKind::Blood => &pictures.blood_overlay,
		LayerKind::Dirt => &pictures.dirt_overlay,
	};
	let overlay = overlay.resampled(texture.width, texture.height);
	let mask = &pictures.blood_masks[&part];
	let layer: Vec<_> = overlay
		.texels
		.iter()
		.zip(&mask.alpha)
		.map(|(texel, mask_alpha)| layer_texel(kind, *texel, *mask_alpha, intensity))
		.collect();
	texture.draw_premultiplied_over(&layer);
}

/// The garment's picture at the size of the body texture: cut to the parts it covers, hue shifted when it has a hue, tinted.
fn garment_layer(
	garment: &GarmentLayer,
	size: (u32, u32),
) -> FloatPicture {
	let mut picture = garment.picture.resampled(size.0, size.1);
	if let Some(covers) = &garment.covers {
		picture.cut_by_mask(covers);
	}
	if garment.hue != 0.0 {
		picture.shift_hue(garment.hue);
	}
	picture.multiply_colour(garment.tint);
	picture
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::character_model::compose::mask_pictures::load_composer_pictures;

	fn flat(
		colour: [f32; 4],
		size: u32,
	) -> FloatPicture {
		FloatPicture {
			width: size,
			height: size,
			texels: vec![colour; (size * size) as usize],
		}
	}

	fn pictures() -> Option<ComposerPictures> {
		let install = pz_core::local_config::oracle_install().ok()?;
		load_composer_pictures(&install).ok()
	}

	#[test]
	fn the_skin_stays_where_a_visible_part_keeps_it_and_a_garment_shows_where_the_skin_is_cut() {
		let Some(pictures) = pictures() else {
			return;
		};
		let size = 256;
		let skin = flat([0.8, 0.6, 0.5, 1.0], size);
		let mut visible = MaskAlpha::empty(size, size);
		for (index, alpha) in visible.alpha.iter_mut().enumerate() {
			*alpha = if index % 2 == 0 {
				1.0
			} else {
				0.0
			};
		}
		let shirt = GarmentLayer {
			picture: flat([0.0, 0.0, 1.0, 1.0], size),
			tint: [1.0, 1.0, 1.0],
			hue: 0.0,
			covers: None,
		};
		let texture = compose_body_texture(
			&pictures,
			&BodyTextureInputs {
				skin: &skin,
				amounts: &[],
				visible: &visible,
				garments: std::slice::from_ref(&shirt),
			},
		);
		// the garment is opaque everywhere here, so it covers the skin: a cut texel and a kept one both end blue
		assert_eq!(texture.texels[0], [0.0, 0.0, 1.0, 1.0]);
		let without = compose_body_texture(
			&pictures,
			&BodyTextureInputs {
				skin: &skin,
				amounts: &[],
				visible: &visible,
				garments: &[],
			},
		);
		assert_eq!(without.texels[0], [0.8, 0.6, 0.5, 1.0]);
		assert_eq!(without.texels[1][3], 0.0);
	}

	#[test]
	fn blood_on_a_part_darkens_the_skin_where_its_mask_is() {
		let Some(pictures) = pictures() else {
			return;
		};
		let size = 256;
		let skin = flat([0.8, 0.6, 0.5, 1.0], size);
		let everywhere = MaskAlpha {
			width: size,
			height: size,
			alpha: vec![1.0; (size * size) as usize],
		};
		let bloody = compose_body_texture(
			&pictures,
			&BodyTextureInputs {
				skin: &skin,
				amounts: &[BloodAmount {
					part: BloodBodyPart::TorsoUpper,
					dirt: 0.0,
					blood: 1.0,
				}],
				visible: &everywhere,
				garments: &[],
			},
		);
		let chest = &pictures.blood_masks[&BloodBodyPart::TorsoUpper];
		let inside =
			chest.alpha.iter().position(|a| *a > 0.5).expect("the chest mask has a strong texel");
		let outside =
			chest.alpha.iter().position(|a| *a == 0.0).expect("the chest mask has an empty texel");
		assert_eq!(bloody.texels[outside], [0.8, 0.6, 0.5, 1.0]);
		assert_ne!(bloody.texels[inside], [0.8, 0.6, 0.5, 1.0]);
		// the blood is dark red: the red channel is at most the blood red, so nowhere brighter than the skin's red
		assert!(bloody.texels[inside][0] <= 0.8 + 1e-6);
	}
}
