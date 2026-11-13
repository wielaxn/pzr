//! One member of the finder family (CO8), named by its four choices: what it hands back, what it matches, how its function is used and how far
//! it reaches. The name is the four words joined (`getFirst` + `Type` + `EvalArg` + `Recurse`).

use pz_lua::ParamType;

use crate::support::params::{INT, TEXT, class};

/// What the finder hands back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
	/// The first match.
	First,
	/// Up to a number of matches, in a list.
	Some,
	/// Every match, in a list.
	All,
	/// How many match.
	Count,
	/// The best match: by the item's condition or by a comparison function.
	Best,
	/// Whether anything matches.
	Contains,
}

/// What the finder matches by its own argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Middle {
	/// Nothing: the function chooses.
	Nothing,
	/// A type text.
	Type,
	/// A category.
	Category,
	/// A tag.
	Tag,
	/// `getBest` only: the highest condition wins (the match is a type text, unless a function chooses).
	Condition,
}

/// How the finder's Lua function is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FunctionUse {
	/// No function for a typed match; the one function of a match-less finder (`getAll(function)`).
	Plain,
	/// A function that is called with the item.
	Eval,
	/// A function that is called with the item and one more argument.
	EvalArg,
}

/// How far the finder looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
	Here,
	Recurse,
}

/// One finder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Finder {
	pub outcome: Outcome,
	pub middle: Middle,
	pub function: FunctionUse,
	pub reach: Reach,
}

/// The names the build's Lua-visible list does not have although the four choices make them: the argument form without recursion of a first
/// match by type or tag, and three of the `contains` family.
const MISSING_NAMES: [&str; 5] = [
	"getFirstTypeEvalArg",
	"getFirstTagEvalArg",
	"containsTypeEval",
	"containsTypeEvalArg",
	"containsTagEvalArg",
];

/// The names `contains(text)`, `containsType(text)` and `containsTypeRecurse(text)` share with the text forms of `contains`: the container's own
/// members answer them (they skip broken items).
const TEXT_FORM_NAMES: [&str; 2] = ["containsType", "containsTypeRecurse"];

const OUTCOMES: [Outcome; 6] =
	[Outcome::First, Outcome::Some, Outcome::All, Outcome::Count, Outcome::Best, Outcome::Contains];
const MIDDLES: [Middle; 5] =
	[Middle::Nothing, Middle::Type, Middle::Category, Middle::Tag, Middle::Condition];
const FUNCTIONS: [FunctionUse; 3] = [FunctionUse::Plain, FunctionUse::Eval, FunctionUse::EvalArg];
const REACHES: [Reach; 2] = [Reach::Here, Reach::Recurse];

impl Finder {
	/// Every finder of the family, in a fixed order.
	pub fn all() -> Vec<Finder> {
		let mut all = Vec::new();
		for outcome in OUTCOMES {
			for middle in MIDDLES {
				for function in FUNCTIONS {
					for reach in REACHES {
						let finder = Finder {
							outcome,
							middle,
							function,
							reach,
						};
						if finder.exists() {
							all.push(finder);
						}
					}
				}
			}
		}
		all
	}

	fn exists(&self) -> bool {
		self.middle_fits_outcome()
			&& self.function_fits_middle()
			&& !MISSING_NAMES.contains(&self.name().as_str())
			&& !TEXT_FORM_NAMES.contains(&self.name().as_str())
	}

	fn middle_fits_outcome(&self) -> bool {
		match self.outcome {
			Outcome::First | Outcome::Some | Outcome::All => self.middle != Middle::Condition,
			Outcome::Count | Outcome::Contains => {
				!matches!(self.middle, Middle::Category | Middle::Condition)
			}
			Outcome::Best => {
				matches!(self.middle, Middle::Nothing | Middle::Type | Middle::Condition)
			}
		}
	}

	/// A category has no function of its own; `contains` with no match and no function is the container's text and item forms.
	fn function_fits_middle(&self) -> bool {
		match self.middle {
			Middle::Category => self.function == FunctionUse::Plain,
			Middle::Nothing => {
				self.outcome != Outcome::Contains || self.function != FunctionUse::Plain
			}
			_ => true,
		}
	}

	/// The name of the member.
	pub fn name(&self) -> String {
		let outcome = match self.outcome {
			Outcome::First => "getFirst",
			Outcome::Some => "getSome",
			Outcome::All => "getAll",
			Outcome::Count => "getCount",
			Outcome::Best => "getBest",
			Outcome::Contains => "contains",
		};
		let middle = match self.middle {
			Middle::Nothing => "",
			Middle::Type => "Type",
			Middle::Category => "Category",
			Middle::Tag => "Tag",
			Middle::Condition => "Condition",
		};
		let function = match self.function {
			FunctionUse::Plain => "",
			FunctionUse::Eval => "Eval",
			FunctionUse::EvalArg => "EvalArg",
		};
		let reach = match self.reach {
			Reach::Here => "",
			Reach::Recurse => "Recurse",
		};
		format!("{outcome}{middle}{function}{reach}")
	}

	/// Whether the finder takes a Lua function that tells which items count. A match-less finder always does; the highest-condition finder
	/// takes a type text unless a function is named.
	pub fn has_function(&self) -> bool {
		self.function != FunctionUse::Plain || self.middle == Middle::Nothing
	}

	/// Whether the finder takes a type text (a typed match, or the highest condition of a type).
	pub fn has_type_text(&self) -> bool {
		self.middle == Middle::Type || (self.middle == Middle::Condition && !self.has_function())
	}

	/// Whether the finder takes a comparison function: a `getBest` that is not by condition.
	pub fn has_comparison(&self) -> bool {
		self.outcome == Outcome::Best && self.middle != Middle::Condition
	}

	/// What the member returns, in the bridge's terms.
	pub fn returns(&self) -> &'static str {
		match self.outcome {
			Outcome::First | Outcome::Best => "InventoryItem",
			Outcome::Some | Outcome::All => "ArrayList",
			Outcome::Count => "int",
			Outcome::Contains => "boolean",
		}
	}

	/// The parameters, without the optional list of `getSome` and `getAll`: the match argument, the function and its argument, the count, the
	/// comparison function.
	pub fn params(&self) -> Vec<ParamType> {
		let mut params = Vec::new();
		match self.middle {
			Middle::Type | Middle::Category => params.push(TEXT),
			Middle::Tag => params.push(class("ItemTag")),
			Middle::Condition if self.has_type_text() => params.push(TEXT),
			Middle::Nothing | Middle::Condition => {}
		}
		if self.has_function() {
			params.push(ParamType::LuaFunction);
		}
		if self.takes_function_argument() {
			params.push(ParamType::Object);
		}
		if self.takes_count() {
			params.push(INT);
		}
		if self.has_comparison() {
			params.push(ParamType::LuaFunction);
		}
		params
	}

	/// Whether the function is called with one more argument.
	pub fn takes_function_argument(&self) -> bool {
		self.function == FunctionUse::EvalArg
	}

	/// Whether the finder takes the number of matches it gives at most.
	pub fn takes_count(&self) -> bool {
		self.outcome == Outcome::Some
	}

	/// Whether the member also has a form that takes a list to fill.
	pub fn takes_list(&self) -> bool {
		matches!(self.outcome, Outcome::Some | Outcome::All)
	}
}

#[cfg(test)]
mod tests {
	use std::collections::HashSet;

	use super::*;

	fn names() -> Vec<String> {
		Finder::all().iter().map(Finder::name).collect()
	}

	#[test]
	fn the_names_are_made_of_the_four_choices() {
		let names = names();
		for expected in [
			"getFirstTypeRecurse",
			"getAllCategoryRecurse",
			"getSomeTagEvalArgRecurse",
			"getBestEvalRecurse",
			"getBestConditionEvalArg",
			"getCountEval",
			"containsEvalRecurse",
			"containsTagEvalRecurse",
			"getAll",
			"getFirstEvalArg",
		] {
			assert!(names.iter().any(|name| name == expected), "{expected}");
		}
	}

	#[test]
	fn the_names_the_original_lacks_are_not_made() {
		let names = names();
		for absent in ["getFirstTypeEvalArg", "containsTypeEval", "getCountCategory", "getBestTag"]
		{
			assert!(!names.iter().any(|name| name == absent), "{absent}");
		}
	}

	#[test]
	fn the_family_has_105_names() {
		assert_eq!(names().len(), 105);
	}

	#[test]
	fn no_name_is_made_twice() {
		let names = names();
		assert_eq!(names.len(), names.iter().collect::<HashSet<_>>().len());
	}

	#[test]
	fn a_best_by_comparison_takes_the_comparison_function_last() {
		let best = Finder {
			outcome: Outcome::Best,
			middle: Middle::Type,
			function: FunctionUse::Eval,
			reach: Reach::Recurse,
		};
		assert_eq!(best.params(), vec![TEXT, ParamType::LuaFunction, ParamType::LuaFunction]);
	}

	#[test]
	fn the_highest_condition_of_a_type_takes_the_text_and_no_function() {
		let best = Finder {
			outcome: Outcome::Best,
			middle: Middle::Condition,
			function: FunctionUse::Plain,
			reach: Reach::Here,
		};
		assert_eq!(best.params(), vec![TEXT]);
		assert_eq!(best.name(), "getBestCondition");
	}
}
