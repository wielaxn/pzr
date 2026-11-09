//! One clip of a node's blend field and the bone weights of a sub-layer node (spec `spec/render/animation-state.md` AS16, AS18).

use pz_data::text_number::parse_decimal;
use pz_data::xml::Element;

/// A clip at a point of the plane of the node's two scalars (`m_2DBlends`).
#[derive(Debug, Clone, PartialEq)]
pub struct BlendEntry {
	/// The number the triangles name this entry by.
	pub reference_id: u32,
	pub clip: String,
	pub x: f32,
	pub y: f32,
}

/// A bone and the weight a sub-layer node has on it (`m_SubStateBoneWeights`).
#[derive(Debug, Clone, PartialEq)]
pub struct BoneWeight {
	pub bone: String,
	pub weight: f32,
	/// The weight goes to all the bone's descendants too (the default when the file does not say).
	pub include_descendants: bool,
}

fn number_of(element: &Element, tag: &str) -> f32 {
	element
		.child(tag)
		.and_then(|child| parse_decimal(&child.text))
		.unwrap_or(0.0) as f32
}

pub(super) fn read_blend_entry(element: &Element, position: usize) -> BlendEntry {
	BlendEntry {
		reference_id: element
			.attribute("referenceID")
			.and_then(|text| text.trim().parse().ok())
			.unwrap_or(position as u32 + 1),
		clip: element
			.child("m_AnimName")
			.map(|child| child.text.trim().to_owned())
			.unwrap_or_default(),
		x: number_of(element, "m_XPos"),
		y: number_of(element, "m_YPos"),
	}
}

pub(super) fn read_bone_weight(element: &Element) -> BoneWeight {
	BoneWeight {
		bone: element
			.child("boneName")
			.map(|child| child.text.trim().to_owned())
			.unwrap_or_default(),
		weight: element
			.child("weight")
			.and_then(|child| parse_decimal(&child.text))
			.unwrap_or(1.0) as f32,
		// Absent means yes: the install's files only ever write the tag to say `false` (470 entries, none say `true`).
		include_descendants: element
			.child("includeDescendants")
			.is_none_or(|child| !child.text.trim().eq_ignore_ascii_case("false")),
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_data::xml::parse_xml;

	fn weight_of(xml: &str) -> BoneWeight {
		read_bone_weight(&parse_xml(xml).expect("xml"))
	}

	#[test]
	fn a_bone_weight_reaches_the_descendants_unless_the_entry_says_not() {
		let plain = weight_of("<w><boneName>Bip01_Neck</boneName></w>");
		assert!(plain.include_descendants && plain.weight == 1.0);
		let stated = weight_of(
			"<w><boneName>Bip01_Neck</boneName><weight>0.40</weight><includeDescendants>false</includeDescendants></w>",
		);
		assert!(!stated.include_descendants && (stated.weight - 0.4).abs() < 1e-6);
		let yes = weight_of(
			"<w><boneName>Bip01_Neck</boneName><includeDescendants>true</includeDescendants></w>",
		);
		assert!(yes.include_descendants);
	}
}
