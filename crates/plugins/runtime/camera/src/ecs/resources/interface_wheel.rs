//! The turns of the mouse wheel an interface above the game left to the camera.

use crate::logic::rules::CameraRules;

/// When the interface owns the wheel (a game under the interface layer), the camera zooms by these turns only: the turns of the last interface pass that no element
/// took (a pane that scrolls by the wheel, a menu). With no interface, the camera reads the mouse's own turns.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InterfaceWheel {
	pub owned: bool,
	pub steps: Vec<f32>,
	/// The pointer is over a visible interface element (a pane, a window, the Escape menu's screen), whether or not it took the turn.
	pub over_interface: bool,
	/// The camera's rules say no turn zooms while the pointer is over an element.
	pub none_over_interface: bool,
}

impl InterfaceWheel {
	/// A wheel that follows the camera's rule about the interface.
	pub fn following(rules: &CameraRules) -> InterfaceWheel {
		InterfaceWheel {
			none_over_interface: rules.no_zoom_over_interface,
			..InterfaceWheel::default()
		}
	}

	/// Takes the answers of this frame's interface pass: the mouse's turns, whether an element took them and whether the pointer is over an element.
	pub fn hand_over(
		&mut self,
		mouse_turns: &[f32],
		taken: bool,
		over_interface: bool,
	) {
		self.owned = true;
		self.steps = if taken { Vec::new() } else { mouse_turns.to_vec() };
		self.over_interface = over_interface;
	}

	/// The turns the camera zooms by this frame: the mouse's own, or the ones the interface left. With the rule on, no turn zooms while the
	/// pointer is over an element, whether or not the element took it.
	pub fn steps_for<'a>(
		&'a self,
		mouse_steps: &'a [f32],
	) -> &'a [f32] {
		if !self.owned {
			return mouse_steps;
		}
		// pzr:ext Q346 no wheel turn zooms the camera while the pointer is over any interface element or the Escape menu; the stock zooms over most of them
		if self.none_over_interface && self.over_interface {
			return &[];
		}
		&self.steps
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const TURNS: [f32; 2] = [1.0, 1.0];

	fn wheel(
		none_over_interface: bool,
		over_interface: bool,
		taken: bool,
	) -> InterfaceWheel {
		InterfaceWheel {
			owned: true,
			steps: if taken {
				Vec::new()
			} else {
				TURNS.to_vec()
			},
			over_interface,
			none_over_interface,
		}
	}

	#[test]
	fn with_no_interface_the_camera_reads_the_mouse_turns() {
		assert_eq!(InterfaceWheel::default().steps_for(&TURNS), &TURNS);
	}

	#[test]
	fn the_stock_zooms_by_every_turn_no_element_took_even_over_an_element() {
		assert_eq!(wheel(false, true, false).steps_for(&TURNS), &TURNS);
		assert!(wheel(false, true, true).steps_for(&TURNS).is_empty());
	}

	#[test]
	fn with_the_rule_on_no_turn_zooms_while_the_pointer_is_over_an_element() {
		assert!(wheel(true, true, false).steps_for(&TURNS).is_empty());
		assert!(wheel(true, true, true).steps_for(&TURNS).is_empty());
		assert_eq!(wheel(true, false, false).steps_for(&TURNS), &TURNS);
	}

	#[test]
	fn the_wheel_follows_the_rule_of_the_cameras_rules() {
		assert!(InterfaceWheel::following(&CameraRules::CLEAN).none_over_interface);
		assert!(!InterfaceWheel::following(&CameraRules::FAITHFUL).none_over_interface);
	}
}
