//! The cut of a mesh's own texture: its alpha is multiplied by the union of the mask pictures of the parts that no outer garment covers, so the mesh has
//! no texels, and the shader draws none, where an outer garment lies. spec: spec/render/clothing-layers.md CL3 (anim.assembly.layers.001).

use pz_assets::RgbaImage;

use super::body_texture::union_of_part_masks;
use super::mask_pictures::PartMasks;
use super::picture_ops::FloatPicture;
use crate::character_model::look::TextureCut;

/// CL3: `texture` with its alpha cut by the mask pictures of `cut.parts` in `cut.folder`; the colours stay. A texel in no visible part's mask goes
/// too, and with no visible part nothing is left.
pub fn cut_texture(
	texture: &RgbaImage,
	cut: &TextureCut,
	masks: &mut PartMasks,
) -> RgbaImage {
	let mut picture = FloatPicture::from_rgba8(texture);
	let names: Vec<&str> = cut.parts.iter().map(String::as_str).collect();
	let visible = union_of_part_masks(masks, &cut.folder, &names, (picture.width, picture.height));
	picture.cut_by_mask(&visible);
	picture.to_rgba8()
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::character_model::compose::mask_pictures::DEFAULT_MASKS_FOLDER;

	fn white(size: u32) -> RgbaImage {
		RgbaImage {
			width: size,
			height: size,
			pixels: vec![255; (size * size * 4) as usize],
		}
	}

	fn masks() -> Option<PartMasks> {
		let install = pz_core::local_config::oracle_install()
			.ok()
			.filter(|path| path.join("media/textures/Body/Masks").is_dir())?;
		Some(PartMasks::at(&install))
	}

	fn cut_to(parts: &[&str]) -> TextureCut {
		TextureCut {
			folder: DEFAULT_MASKS_FOLDER.to_owned(),
			parts: parts.iter().map(|part| (*part).to_owned()).collect(),
		}
	}

	// ledger: anim.assembly.layers.001
	#[test]
	fn the_texture_is_kept_where_a_visible_part_has_its_mask_and_the_colours_stay() {
		let Some(mut masks) = masks() else {
			return;
		};
		let cut = cut_texture(&white(256), &cut_to(&["Head"]), &mut masks);
		let head = masks.part_mask(DEFAULT_MASKS_FOLDER, "Head").expect("the head mask").clone();
		for (texel, mask) in cut.pixels.chunks(4).zip(&head.alpha) {
			assert_eq!(texel[..3], [255, 255, 255]);
			assert_eq!(texel[3], (mask * 255.0).round() as u8);
		}
	}

	// ledger: anim.assembly.layers.001
	#[test]
	fn with_no_visible_part_nothing_is_left_and_a_larger_texture_is_cut_through_the_scaled_mask() {
		let Some(mut masks) = masks() else {
			return;
		};
		assert!(cut_texture(&white(256), &cut_to(&[]), &mut masks).pixels.chunks(4).all(|texel| texel[3] == 0));
		let large = cut_texture(&white(512), &cut_to(&["Head"]), &mut masks);
		let small = cut_texture(&white(256), &cut_to(&["Head"]), &mut masks);
		assert_eq!(large.width, 512);
		assert_eq!(large.pixels[(300 * 512 + 100) * 4 + 3], small.pixels[(150 * 256 + 50) * 4 + 3]);
	}
}
