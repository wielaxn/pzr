//! The character joypad bindings: which controller input does each control of the game (spec/ui/joypad.md J20).
//!
//! A binding is a controller button, a trigger or stick-length range, or nothing. The table holds the current binding of every control and
//! the defaults; the shipped Lua edits it (the preset it applies at start, the controller screen).

/// The buttons of a controller, in the order of the enum the Lua sees.
pub const BUTTONS: [&str; 15] = [
	"A",
	"B",
	"X",
	"Y",
	"LeftStick",
	"RightStick",
	"LeftBump",
	"RightBump",
	"Back",
	"Start",
	"Guide",
	"DPadLeft",
	"DPadRight",
	"DPadUp",
	"DPadDown",
];
/// The one-value axes (triggers and the stick components), in the order of the enum the Lua sees.
pub const AXES_1D: [&str; 6] =
	["LeftTrigger", "RightTrigger", "LeftStickX", "LeftStickY", "RightStickX", "RightStickY"];
/// The two-value axes (the sticks).
pub const AXES_2D: [&str; 2] = ["LeftStick", "RightStick"];

/// A range's open end is stored as a number above 1 (J20).
pub const OPEN_MAXIMUM: f32 = 2.0;
/// The lower end of the range an axis input gets when it is added to a control (J20).
pub const ADDED_AXIS_MINIMUM: f32 = 0.5;

/// What a control is bound to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum JoypadInput {
	Nothing,
	Button(usize),
	/// A trigger or stick component, with the range of its value that counts as down: from `min` up to `max`, excluded.
	Axis1d {
		axis: usize,
		min: f32,
		max: f32,
	},
	/// A stick, with the range of its length.
	Axis2d {
		axis: usize,
		min: f32,
		max: f32,
	},
}

impl JoypadInput {
	/// The lower end of an axis binding, 0 for a button or nothing.
	pub fn minimum(self) -> f32 {
		match self {
			JoypadInput::Axis1d {
				min,
				..
			}
			| JoypadInput::Axis2d {
				min,
				..
			} => min,
			_ => 0.0,
		}
	}

	/// The upper end of an axis binding, 0 for a button or nothing.
	pub fn maximum(self) -> f32 {
		match self {
			JoypadInput::Axis1d {
				max,
				..
			}
			| JoypadInput::Axis2d {
				max,
				..
			} => max,
			_ => 0.0,
		}
	}

	/// Whether the range has no upper end: the maximum is above 1.
	pub fn is_open(self) -> bool {
		self.maximum() > 1.0
	}

	/// Whether the binding uses the same input as another, whatever the ranges.
	pub fn same_input(
		self,
		other: JoypadInput,
	) -> bool {
		match (self, other) {
			(JoypadInput::Button(a), JoypadInput::Button(b)) => a == b,
			(
				JoypadInput::Axis1d {
					axis: a,
					..
				},
				JoypadInput::Axis1d {
					axis: b,
					..
				},
			) => a == b,
			(
				JoypadInput::Axis2d {
					axis: a,
					..
				},
				JoypadInput::Axis2d {
					axis: b,
					..
				},
			) => a == b,
			_ => false,
		}
	}
}

fn button(name: &str) -> JoypadInput {
	JoypadInput::Button(BUTTONS.iter().position(|b| *b == name).expect("a button of the table"))
}

fn trigger(
	name: &str,
	min: f32,
) -> JoypadInput {
	JoypadInput::Axis1d {
		axis: AXES_1D.iter().position(|a| *a == name).expect("an axis of the table"),
		min,
		max: OPEN_MAXIMUM,
	}
}

fn stick(
	name: &str,
	min: f32,
) -> JoypadInput {
	JoypadInput::Axis2d {
		axis: AXES_2D.iter().position(|a| *a == name).expect("a stick of the table"),
		min,
		max: OPEN_MAXIMUM,
	}
}

/// The controls of the game that have a controller binding, in the order of the enum, with their defaults (J20).
pub fn control_defaults() -> Vec<(&'static str, JoypadInput)> {
	vec![
		("Aim", stick("RightStick", 0.1)),
		("PrecisionAim", trigger("RightTrigger", -0.8)),
		("Melee", trigger("LeftTrigger", -0.8)),
		("Attack", trigger("RightTrigger", 0.93)),
		("Run", stick("LeftStick", 0.975)),
		("Interact", button("A")),
		("WalkTo", JoypadInput::Nothing),
		("Crouch", button("LeftStick")),
		("ReloadWeapon", button("RightBump")),
		("RackFirearm", button("LeftBump")),
		("Sprint", button("RightStick")),
		("CancelAction", button("B")),
		("ManualFloorAtk", button("LeftBump")),
		("Inventory", button("Y")),
		("Loot", button("X")),
		("ClosePanel", button("B")),
		("CycleLoot", button("RightBump")),
		("CycleInventory", button("LeftBump")),
		("CycleTabsLeft", button("LeftBump")),
		("CycleTabsRight", button("RightBump")),
		("TransferItem", button("X")),
		("InteractOptions", button("X")),
		("ClimbThrough", button("B")),
		("SmashWindow", button("B")),
		("Brakes", button("B")),
		("CruiseControl", button("X")),
		("ZoomIn", JoypadInput::Nothing),
		("ZoomOut", JoypadInput::Nothing),
	]
}

/// The current bindings of the 28 controls.
#[derive(Clone, Debug)]
pub struct CharacterBindings {
	names: Vec<&'static str>,
	defaults: Vec<JoypadInput>,
	current: Vec<JoypadInput>,
}

impl Default for CharacterBindings {
	fn default() -> Self {
		let rows = control_defaults();
		CharacterBindings {
			names: rows.iter().map(|(name, _)| *name).collect(),
			defaults: rows.iter().map(|(_, input)| *input).collect(),
			current: rows.iter().map(|(_, input)| *input).collect(),
		}
	}
}

impl CharacterBindings {
	/// The names of the controls in order.
	pub fn names(&self) -> &[&'static str] {
		&self.names
	}

	/// The position of a control by name.
	pub fn position_of(
		&self,
		name: &str,
	) -> Option<usize> {
		self.names.iter().position(|own| *own == name)
	}

	/// What the control is bound to now.
	pub fn binding(
		&self,
		control: usize,
	) -> JoypadInput {
		self.current.get(control).copied().unwrap_or(JoypadInput::Nothing)
	}

	/// Binds the control to an input outright (`setBinding`).
	pub fn set_binding(
		&mut self,
		control: usize,
		input: JoypadInput,
	) {
		if let Some(slot) = self.current.get_mut(control) {
			*slot = input;
		}
	}

	/// Adds an input to a control: nothing when it already uses that input; a button replaces the binding; an axis becomes the range from 0.5 up.
	pub fn add_binding(
		&mut self,
		control: usize,
		input: JoypadInput,
	) {
		if self.binding(control).same_input(input) {
			return;
		}
		let ranged = match input {
			JoypadInput::Axis1d {
				axis,
				..
			} => JoypadInput::Axis1d {
				axis,
				min: ADDED_AXIS_MINIMUM,
				max: OPEN_MAXIMUM,
			},
			JoypadInput::Axis2d {
				axis,
				..
			} => JoypadInput::Axis2d {
				axis,
				min: ADDED_AXIS_MINIMUM,
				max: OPEN_MAXIMUM,
			},
			other => other,
		};
		self.set_binding(control, ranged);
	}

	/// Clears the binding only when it is that input.
	pub fn remove_binding(
		&mut self,
		control: usize,
		input: JoypadInput,
	) {
		if self.binding(control).same_input(input) {
			self.set_binding(control, JoypadInput::Nothing);
		}
	}

	/// Copies another control's binding here and clears the other; a control moved onto itself is unchanged.
	pub fn move_binding(
		&mut self,
		to: usize,
		from: usize,
	) {
		if to == from {
			return;
		}
		let moved = self.binding(from);
		self.set_binding(to, moved);
		self.set_binding(from, JoypadInput::Nothing);
	}

	/// Restores one control's default.
	pub fn set_default(
		&mut self,
		control: usize,
	) {
		if let Some(default) = self.defaults.get(control).copied() {
			self.set_binding(control, default);
		}
	}

	/// Restores every control's default, including "none".
	pub fn set_all_to_default(&mut self) {
		self.current = self.defaults.clone();
	}

	/// The controls whose binding uses this input, in order.
	pub fn find(
		&self,
		input: JoypadInput,
	) -> Vec<usize> {
		(0..self.current.len()).filter(|&control| self.binding(control).same_input(input)).collect()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_table_has_the_28_controls_with_the_defaults_of_the_spec() {
		let table = CharacterBindings::default();
		assert_eq!(table.names().len(), 28);
		let aim = table.binding(table.position_of("Aim").unwrap());
		assert_eq!((aim.minimum(), aim.is_open()), (0.1, true));
		let run = table.binding(table.position_of("Run").unwrap());
		assert_eq!(run.minimum(), 0.975);
		assert_eq!(table.binding(table.position_of("WalkTo").unwrap()), JoypadInput::Nothing);
	}

	#[test]
	fn finding_a_button_lists_the_controls_in_order() {
		let table = CharacterBindings::default();
		let b = JoypadInput::Button(1);
		let found: Vec<_> = table.find(b).into_iter().map(|c| table.names()[c]).collect();
		assert_eq!(found, ["CancelAction", "ClosePanel", "ClimbThrough", "SmashWindow", "Brakes"]);
	}

	#[test]
	fn adding_an_axis_gives_the_range_from_one_half_and_adding_the_same_input_does_nothing() {
		let mut table = CharacterBindings::default();
		let walk = table.position_of("WalkTo").unwrap();
		let left_trigger = JoypadInput::Axis1d {
			axis: 0,
			min: 0.0,
			max: 0.0,
		};
		table.add_binding(walk, left_trigger);
		assert_eq!((table.binding(walk).minimum(), table.binding(walk).is_open()), (0.5, true));
		table.set_binding(
			walk,
			JoypadInput::Axis1d {
				axis: 0,
				min: 0.9,
				max: 2.0,
			},
		);
		table.add_binding(walk, left_trigger);
		assert_eq!(table.binding(walk).minimum(), 0.9);
	}

	#[test]
	fn moving_a_binding_clears_the_source_and_resetting_restores_even_none() {
		let mut table = CharacterBindings::default();
		let (aim, walk) = (table.position_of("Aim").unwrap(), table.position_of("WalkTo").unwrap());
		table.move_binding(walk, aim);
		assert_eq!(table.binding(aim), JoypadInput::Nothing);
		assert!(matches!(table.binding(walk), JoypadInput::Axis2d { .. }));
		table.set_all_to_default();
		assert_eq!(table.binding(walk), JoypadInput::Nothing);
		assert!(matches!(table.binding(aim), JoypadInput::Axis2d { .. }));
	}
}
