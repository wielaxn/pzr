//! The state of a window (spec `spec/sim/doors-windows.md` W1, W4).

use super::barricade::Barricade;

/// A window: its sash, its glass, its locks and what is barricaded across it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WindowState {
	pub open: bool,
	/// W4: the glass is broken.
	pub smashed: bool,
	/// W4: the broken glass has been taken out of the frame.
	pub glass_removed: bool,
	pub locked: bool,
	pub permanently_locked: bool,
	pub barricade: Option<Barricade>,
}

impl WindowState {
	/// W1: whether there is a hole to get through: open, smashed or with the glass removed.
	pub fn has_an_opening(&self) -> bool {
		self.open || self.smashed || self.glass_removed
	}

	/// W1, B6: the edge lets a character walk or climb through when it has an opening and no barricade, whatever the barricade holds.
	pub fn is_passable(&self) -> bool {
		self.has_an_opening() && self.barricade.is_none()
	}

	/// W1: glass stops no sight; a barricade of three planks or more, or a sheet, does.
	pub fn barricade_blocks_sight(&self) -> bool {
		self.barricade
			.is_some_and(|barricade| barricade.blocks_sight())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	// spec: W1: open, smashed and glass-removed windows pass; locks change nothing; any barricade closes the window.
	#[test]
	fn a_window_passes_when_it_has_an_opening_and_no_barricade() {
		assert!(!WindowState::default().is_passable());
		for opening in [
			WindowState {
				open: true,
				..WindowState::default()
			},
			WindowState {
				smashed: true,
				..WindowState::default()
			},
			WindowState {
				glass_removed: true,
				..WindowState::default()
			},
		] {
			assert!(opening.is_passable());
			let locked = WindowState {
				locked: true,
				permanently_locked: true,
				..opening
			};
			assert!(locked.is_passable());
			let barred = WindowState {
				barricade: Some(Barricade::empty()),
				..opening
			};
			assert!(!barred.is_passable());
		}
	}
}
