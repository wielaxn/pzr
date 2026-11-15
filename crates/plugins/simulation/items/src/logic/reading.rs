//! What reading a piece of literature does to the reader, as its script says (spec: sim/timed-actions.md TA53).

use pz_data_items::items::ItemScript;

use crate::logic::script_values::number_or;

/// Script stress values are hundredths of the stress bar (derived: foods give theirs the same way).
const STRESS_PERCENT_DIVISOR: f32 = 100.0;

/// The changes one reading adds to the reader's statistics, in the units of those statistics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReadingEffects {
	pub boredom: f32,
	pub unhappiness: f32,
	pub stress: f32,
}

impl ReadingEffects {
	/// The changes the item's script lists: boredom and unhappiness as written, stress in hundredths of the bar.
	pub fn from_script(script: &ItemScript) -> ReadingEffects {
		ReadingEffects {
			boredom: number_or(script, "boredomchange", 0.0),
			unhappiness: number_or(script, "unhappychange", 0.0),
			stress: number_or(script, "stresschange", 0.0) / STRESS_PERCENT_DIVISOR,
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::test_support::one;

	#[test]
	fn a_comic_lowers_boredom_unhappiness_and_stress() {
		let l = one(
			"module T { item Comic { ItemType = base:literature, BoredomChange = -30, StressChange = -20, UnhappyChange = -20, } }",
		);
		let effects = ReadingEffects::from_script(l.catalog.get("T.Comic").unwrap());
		assert_eq!(
			effects,
			ReadingEffects {
				boredom: -30.0,
				unhappiness: -20.0,
				stress: -0.2
			}
		);
	}

	#[test]
	fn a_script_without_the_keys_changes_nothing() {
		let l = one("module T { item Plain { ItemType = base:literature, } }");
		let effects = ReadingEffects::from_script(l.catalog.get("T.Plain").unwrap());
		assert_eq!(
			effects,
			ReadingEffects {
				boredom: 0.0,
				unhappiness: 0.0,
				stress: 0.0
			}
		);
	}
}
