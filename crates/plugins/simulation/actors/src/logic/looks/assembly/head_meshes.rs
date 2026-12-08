//! Hair and beard. spec: render.models.assembly.001 MA7, render.models.materials.001 MM11.

use pz_data_appearance::beard::BeardStyles;
use pz_data_appearance::clothing_item::ClothingItemAsset;
use pz_data_appearance::hair::{HairStyle, HairStyles, Sex};

use super::layer_coverage::LayerCoverage;
use super::mesh_spec::{Attachment, MeshRole, MeshSpec};
use crate::logic::looks::dressing::colour::Tint;

/// The text of a hat category that keeps a beard from showing.
const NO_BEARD: &str = "nobeard";

/// CL8: the category of the hat that gives the hair its alternate: the first worn garment, innermost first, that is a hat.
pub fn hat_category<'a>(garments: &[&'a ClothingItemAsset]) -> Option<&'a str> {
	garments
		.iter()
		.find(|asset| asset.is_hat())
		.and_then(|asset| asset.hat_category.as_deref())
}

/// CL8: whether the beard is kept from showing: the first worn garment, innermost first, whose category is a mask's decides, and a category that
/// contains `nobeard` hides it.
pub fn hides_beard(garments: &[&ClothingItemAsset]) -> bool {
	garments
		.iter()
		.find(|asset| asset.is_mask())
		.and_then(|asset| asset.hat_category.as_deref())
		.is_some_and(|category| category.to_ascii_lowercase().contains(NO_BEARD))
}

/// MA7: the hair mesh of the style the character has, the alternate for the hat when one is worn. Nothing for a style that is not found, has no
/// model or texture, or has no alternate for the hat's category.
pub fn hair_mesh(
	styles: &HairStyles,
	female: bool,
	style_name: &str,
	hat_category: Option<&str>,
	colour: Tint,
) -> Option<MeshSpec> {
	let sex = if female {
		Sex::Female
	} else {
		Sex::Male
	};
	let own = styles.find(sex, style_name)?;
	let shown: &HairStyle = match hat_category {
		Some(category) => styles.alternate_for_hat(own, category)?,
		None => own,
	};
	if !shown.is_valid() {
		return None;
	}
	Some(head_mesh(MeshRole::Hair, shown.model.as_deref()?, &shown.texture, colour))
}

/// MA7: the beard mesh of a man: nothing for a woman, an unknown or empty style, or under a garment that hides the beard.
pub fn beard_mesh(
	beards: &BeardStyles,
	female: bool,
	style_name: Option<&str>,
	hidden_by_garment: bool,
	colour: Tint,
) -> Option<MeshSpec> {
	if female || hidden_by_garment {
		return None;
	}
	let style = beards.find(style_name?)?;
	if !style.is_valid() {
		return None;
	}
	Some(head_mesh(MeshRole::Beard, style.model.as_deref()?, &style.texture, colour))
}

fn head_mesh(
	role: MeshRole,
	model: &str,
	texture: &str,
	tint: Tint,
) -> MeshSpec {
	MeshSpec {
		role,
		model: model.trim().replace('\\', "/").to_lowercase(),
		texture: Some(texture.to_owned()),
		tint,
		hue: 0.0,
		shader: None,
		attachment: Attachment::Skinned,
		item_name: String::new(),
		coverage: LayerCoverage::Everywhere,
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_data_appearance::beard::BeardStyle;
	use pz_data_appearance::hair::read_hair_styles_file;

	fn styles() -> HairStyles {
		read_hair_styles_file(
			"<hairStyles><male><name>Long</name><model>skinned/hair/m_long</model><texture>T</texture>\
			 <alternate category='default' style='Short'/><alternate category='nohair' style='Bald'/></male>\
			 <male><name>Short</name><model>skinned/hair/m_short</model><texture>T</texture></male>\
			 <male><name>Bald</name><model></model></male></hairStyles>",
		)
		.unwrap()
	}

	#[test]
	fn the_hair_is_the_style_without_a_hat_and_its_alternate_under_one() {
		let styles = styles();
		let white = Tint::WHITE;
		let open = hair_mesh(&styles, false, "Long", None, white).unwrap();
		assert_eq!(open.model, "skinned/hair/m_long");
		let under_hat = hair_mesh(&styles, false, "Long", Some("default"), white).unwrap();
		assert_eq!(under_hat.model, "skinned/hair/m_short");
		assert_eq!(under_hat.role, MeshRole::Hair);
	}

	#[test]
	fn a_hat_with_no_hair_a_bald_style_and_an_unknown_style_draw_nothing() {
		let styles = styles();
		assert!(hair_mesh(&styles, false, "Long", Some("nohair"), Tint::WHITE).is_none());
		assert!(hair_mesh(&styles, false, "Bald", None, Tint::WHITE).is_none());
		assert!(hair_mesh(&styles, false, "Nothing", None, Tint::WHITE).is_none());
	}

	#[test]
	fn a_beard_needs_a_man_a_style_and_no_garment_that_hides_it() {
		let mut beards = BeardStyles::default();
		beards.add_game_styles(vec![BeardStyle::read(
			&pz_data::xml::parse_xml(
				"<style><name>Full</name><model>skinned/beards/full</model><texture>B</texture></style>",
			)
			.unwrap(),
		)]);
		assert!(beard_mesh(&beards, false, Some("Full"), false, Tint::WHITE).is_some());
		assert!(beard_mesh(&beards, true, Some("Full"), false, Tint::WHITE).is_none());
		assert!(beard_mesh(&beards, false, Some("Full"), true, Tint::WHITE).is_none());
		assert!(beard_mesh(&beards, false, Some(""), false, Tint::WHITE).is_none());
		assert!(beard_mesh(&beards, false, None, false, Tint::WHITE).is_none());
	}

	// ledger: anim.assembly.layers.006
	#[test]
	fn the_first_hat_gives_the_category_and_the_first_mask_decides_the_beard() {
		let garment = |category: &str| {
			let mut asset = ClothingItemAsset::failed("Hat", "g");
			asset.hat_category = Some(category.to_owned());
			asset
		};
		let (first, second, mask) = (garment("default"), garment("nohair"), garment("nobeard"));
		assert_eq!(hat_category(&[&first, &second]), Some("default"));
		assert_eq!(hat_category(&[&mask]), None);
		assert!(hides_beard(&[&mask, &first]) && !hides_beard(&[&first, &mask]));
		assert!(!hides_beard(&[&first, &second]));
	}
}
