//! One condition of an animation node or of a node's transition (spec `spec/render/animation-state.md` AS11).

use pz_data::xml::Element;

/// The kind of test (`m_Type`). An absent or unknown type reads as `Text` (AS11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeConditionKind {
	/// `STRING`: the variable's text equals the value, ignoring case.
	Text,
	/// `STRNEQ`: the variable's text differs from the value.
	TextNotEqual,
	/// `BOOL`: the variable equals the flag.
	Flag,
	/// `EQU`, `NEQ`, `LESS`, `GTR`: numeric tests.
	NumberEqual,
	NumberNotEqual,
	NumberLess,
	NumberGreater,
	/// `ABSLESS`, `ABSGTR`: numeric tests on the absolute value.
	AbsLess,
	AbsGreater,
	/// `OR`: ends the group of tests before it; the node passes when any group passes.
	Or,
}

impl NodeConditionKind {
	fn from_text(text: &str) -> NodeConditionKind {
		match text.trim().to_ascii_uppercase().as_str() {
			"STRNEQ" => NodeConditionKind::TextNotEqual,
			"BOOL" => NodeConditionKind::Flag,
			"EQU" => NodeConditionKind::NumberEqual,
			"NEQ" => NodeConditionKind::NumberNotEqual,
			"LESS" => NodeConditionKind::NumberLess,
			"GTR" => NodeConditionKind::NumberGreater,
			"ABSLESS" => NodeConditionKind::AbsLess,
			"ABSGTR" => NodeConditionKind::AbsGreater,
			"OR" => NodeConditionKind::Or,
			_ => NodeConditionKind::Text,
		}
	}
}

/// A test on one animation variable (`m_Conditions`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeCondition {
	pub variable: String,
	pub kind: NodeConditionKind,
	/// The value as written; `$this`, `$source` and `$target` are replaced when it is tested.
	pub value: String,
}

pub(super) fn read_node_condition(element: &Element) -> NodeCondition {
	let text_of = |tag: &str| {
		element
			.child(tag)
			.map(|child| child.text.trim().to_owned())
			.unwrap_or_default()
	};
	NodeCondition {
		variable: text_of("m_Name"),
		kind: NodeConditionKind::from_text(&text_of("m_Type")),
		value: text_of("m_Value"),
	}
}
