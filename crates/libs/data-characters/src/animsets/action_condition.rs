//! One condition of an action state transition (spec `spec/render/animation-state.md` AS6, `spec/data/anim-sets.md` "Action group fields").

use pz_data::xml::Element;

/// How a `compare` family condition relates the variable to the literal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompareOp {
	Equal,
	NotEqual,
	Less,
	Greater,
	LessEqual,
	GreaterEqual,
}

impl CompareOp {
	/// The operator text of the `compare` element (AS6: `==`, `=`, `!=`, `<>`, `<`, `>`, `<=`, `>=`).
	fn from_symbol(symbol: &str) -> Option<CompareOp> {
		match symbol.trim() {
			"==" | "=" => Some(CompareOp::Equal),
			"!=" | "<>" => Some(CompareOp::NotEqual),
			"<" => Some(CompareOp::Less),
			">" => Some(CompareOp::Greater),
			"<=" => Some(CompareOp::LessEqual),
			">=" => Some(CompareOp::GreaterEqual),
			_ => None,
		}
	}

	/// The operator a shorthand element stands for (AS6: `gtr`, `less`, `equals`, `notEquals`, `lessEqual`, `gtrEqual`).
	fn from_element_name(name: &str) -> Option<CompareOp> {
		match name {
			"gtr" => Some(CompareOp::Greater),
			"less" => Some(CompareOp::Less),
			"equals" => Some(CompareOp::Equal),
			"notEquals" => Some(CompareOp::NotEqual),
			"lessEqual" => Some(CompareOp::LessEqual),
			"gtrEqual" => Some(CompareOp::GreaterEqual),
			_ => None,
		}
	}
}

/// A test on the character's animation variables and events. All conditions of a transition must pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionCondition {
	/// `isTrue` (`wanted` true) and `isFalse` (`wanted` false): the named variable equals the flag.
	Flag { variable: String, wanted: bool },
	/// `compare` and its shorthands: the variable against a literal.
	Compare {
		variable: String,
		op: CompareOp,
		literal: String,
	},
	/// `eventOccurred` (`wanted` true) and `eventNotOccurred`: an event of that name came during this update.
	Event { name: String, wanted: bool },
	/// `lua`: a call to a Lua function that answers true or false.
	Lua { function: String },
	/// An element this reader does not know; the evaluator treats it as failing, so a transition never fires on a test nobody read.
	Unknown { tag: String },
}

/// The conditions an element of tag `conditions` holds, in file order. An element of an unknown kind is skipped.
pub(super) fn read_conditions(conditions: &Element) -> Vec<ActionCondition> {
	conditions.children.iter().map(read_condition).collect()
}

fn read_condition(element: &Element) -> ActionCondition {
	let text = element.text.trim().to_owned();
	let known = match element.tag.as_str() {
		"isTrue" => Some(ActionCondition::Flag {
			variable: text,
			wanted: true,
		}),
		"isFalse" => Some(ActionCondition::Flag {
			variable: text,
			wanted: false,
		}),
		"eventOccurred" => Some(ActionCondition::Event {
			name: text,
			wanted: true,
		}),
		"eventNotOccurred" => Some(ActionCondition::Event {
			name: text,
			wanted: false,
		}),
		"lua" => Some(ActionCondition::Lua { function: text }),
		"compare" => element
			.attribute("op")
			.and_then(CompareOp::from_symbol)
			.and_then(|op| read_comparison(element, op)),
		shorthand => {
			CompareOp::from_element_name(shorthand).and_then(|op| read_comparison(element, op))
		}
	};
	known.unwrap_or_else(|| ActionCondition::Unknown {
		tag: element.tag.clone(),
	})
}

fn read_comparison(element: &Element, op: CompareOp) -> Option<ActionCondition> {
	Some(ActionCondition::Compare {
		variable: element.attribute("a")?.trim().to_owned(),
		op,
		literal: element.attribute("b").unwrap_or("").trim().to_owned(),
	})
}
