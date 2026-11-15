//! The events the Lua reported to a character's action group (`reportEvent`).

/// The names reported since the animation plugin last took them, in the order they were reported. The names of the first slice
/// (`EventLootItem`, `EventAttachItem`, `EventWearClothing`, `EventEating`, `EventRead`) trigger no transition in this build (spec
/// timed-actions TA14), so reporting them is all the engine owes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReportedActionEvents(pub Vec<String>);

impl ReportedActionEvents {
	pub fn report(
		&mut self,
		name: &str,
	) {
		self.0.push(name.to_owned());
	}

	/// The names reported so far; the list is empty afterwards.
	pub fn take(&mut self) -> Vec<String> {
		std::mem::take(&mut self.0)
	}
}
