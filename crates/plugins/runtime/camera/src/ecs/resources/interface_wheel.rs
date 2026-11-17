//! The turns of the mouse wheel an interface above the game left to the camera.

/// When the interface owns the wheel (a game under the interface layer), the camera zooms by these turns only: the turns of the last interface pass that no element
/// took (a pane that scrolls by the wheel, a menu). With no interface, the camera reads the mouse's own turns.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InterfaceWheel {
	pub owned: bool,
	pub steps: Vec<f32>,
}

impl InterfaceWheel {
	/// The turns the camera zooms by this frame: the mouse's own, or the ones the interface left.
	pub fn steps_for<'a>(
		&'a self,
		mouse_steps: &'a [f32],
	) -> &'a [f32] {
		if self.owned {
			&self.steps
		} else {
			mouse_steps
		}
	}
}
