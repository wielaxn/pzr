//! What an action tells the body: the reading flag and the metabolic target (spec timed-actions TA19).

/// The body facts the Lua's actions set. A character without the component is not reading and has no metabolic target.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActionBody {
	/// `setReading`: the character counts as busy (no boredom change by idleness) while it reads.
	pub reading: bool,
	/// `setMetabolicTarget`: the name of the activity (`LightWork`) the energy code is asked to aim at, set again by the action at every update.
	pub metabolic_target: Option<String>,
}
