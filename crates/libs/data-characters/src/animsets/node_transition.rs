//! A transition of an animation node: what plays when this node gives way to another (spec `spec/render/animation-state.md` AS14).

use pz_data::text_number::parse_decimal;
use pz_data::xml::Element;

use super::node_condition::{NodeCondition, read_node_condition};

#[derive(Debug, Clone, PartialEq)]
pub struct NodeTransition {
	/// The name of the node that takes over; empty for a node's own "transition out".
	pub target: String,
	/// A clip played once between the two nodes (absent: only the blend times change).
	pub clip: Option<String>,
	pub blend_in: Option<f32>,
	pub blend_out: Option<f32>,
	pub speed_scale: Option<f32>,
	pub sync_adjust_time: Option<f32>,
	pub conditions: Vec<NodeCondition>,
}

pub(super) fn read_node_transition(element: &Element) -> NodeTransition {
	let text_of = |tag: &str| {
		element
			.child(tag)
			.map(|child| child.text.trim().to_owned())
			.filter(|text| !text.is_empty())
	};
	let number = |tag: &str| {
		text_of(tag)
			.and_then(|text| parse_decimal(&text))
			.map(|value| value as f32)
	};
	NodeTransition {
		target: text_of("m_Target").unwrap_or_default(),
		clip: text_of("m_AnimName"),
		blend_in: number("m_blendInTime"),
		blend_out: number("m_blendOutTime"),
		speed_scale: number("m_speedScale"),
		sync_adjust_time: number("m_SyncAdjustTime"),
		conditions: element
			.children
			.iter()
			.filter(|c| c.tag == "m_Conditions")
			.map(read_node_condition)
			.collect(),
	}
}
