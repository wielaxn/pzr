use pz_ui::ClipEdit;

use super::clip_shape::ClipShape;
use super::draw_state::DrawState;
use super::step::{MarkChange, Step};

/// The most levels the stencil holds: it is 8 bits per pixel (spec/ui/drawing.md D30).
const MOST_LEVELS: usize = 255;

/// The clip as the draw list leaves it. The depth and the shapes belong to one frame; **the clip test itself is kept from frame to frame**, so a
/// set that was never cleared leaves the test on with a stale depth while the marks are wiped: everything drawn afterwards is invisible until a
/// balanced set and clear run (spec/ui/drawing.md D30, render-stage G6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClipState {
	depth: u8,
	shapes: Vec<ClipShape>,
	clip_test: bool,
	reference: u8,
	alpha_test: bool,
}

impl Default for ClipState {
	fn default() -> ClipState {
		ClipState {
			depth: 0,
			shapes: Vec::new(),
			clip_test: false,
			reference: 0,
			alpha_test: true,
		}
	}
}

impl ClipState {
	/// A new frame: the depth is 0 and the alpha test is on; the clip test stays as the last frame left it.
	pub fn begin_frame(&mut self) {
		self.depth = 0;
		self.shapes.clear();
		self.alpha_test = true;
	}

	/// The state quads are drawn under now.
	pub fn draw_state(&self) -> DrawState {
		DrawState {
			clip_test: self.clip_test,
			reference: self.reference,
			alpha_test: self.alpha_test,
		}
	}

	/// Applies a change of the clip; the step that marks the stencil, if the change makes one.
	pub fn apply(
		&mut self,
		edit: ClipEdit,
	) -> Option<Step> {
		match edit {
			ClipEdit::Rectangle(area) => self.raise(ClipShape::Rectangle(area)),
			ClipEdit::Circle(area) => self.raise(ClipShape::Circle(area)),
			ClipEdit::Clear => self.lower(),
			ClipEdit::Suspend => {
				self.clip_test = false;
				self.alpha_test = false;
				None
			}
			ClipEdit::Resume => {
				self.clip_test = true;
				self.alpha_test = true;
				None
			}
			ClipEdit::Repaint(area) => self.repaint(area),
		}
	}

	/// `setStencilRect` or `setStencilCircle`: the shape marks the pixels of the clip so far one level higher, and the test then lets only those
	/// pixels through (nesting is intersection).
	fn raise(
		&mut self,
		shape: ClipShape,
	) -> Option<Step> {
		if self.shapes.len() >= MOST_LEVELS {
			return None;
		}
		let step = Step::Mark {
			change: MarkChange::Raise,
			shape,
			reference: self.depth,
		};
		self.shapes.push(shape);
		self.depth += 1;
		self.clip_test = true;
		self.reference = self.depth;
		Some(step)
	}

	/// `clearStencilRect`: the innermost shape gives its pixels back to the level below; at depth 0 the test is off. A clear at depth 0 does
	/// nothing, so a leaked clip is not undone by an extra clear.
	fn lower(&mut self) -> Option<Step> {
		let shape = self.shapes.pop()?;
		let step = Step::Mark {
			change: MarkChange::Lower,
			shape,
			reference: self.depth,
		};
		self.depth -= 1;
		self.reference = self.depth;
		if self.depth == 0 {
			self.clip_test = false;
		}
		Some(step)
	}

	/// `repaintStencilRect`: marks the rectangle again inside the current depth; nothing at depth 0.
	fn repaint(
		&mut self,
		area: pz_ui::PixelRect,
	) -> Option<Step> {
		if self.depth == 0 {
			return None;
		}
		Some(Step::Mark {
			change: MarkChange::Raise,
			shape: ClipShape::Rectangle(area),
			reference: self.depth - 1,
		})
	}
}

#[cfg(test)]
mod tests {
	use pz_ui::PixelRect;

	use super::*;

	fn area(
		x: i32,
		y: i32,
	) -> PixelRect {
		PixelRect {
			x,
			y,
			width: 10,
			height: 10,
		}
	}

	/// D30: nesting is intersection: the second set marks only where the first mark is (the depth it was made at), and the test is then against
	/// the new depth.
	#[test]
	fn a_nested_set_marks_inside_the_earlier_mark_and_tests_against_the_new_depth() {
		let mut clip = ClipState::default();
		let first = clip.apply(ClipEdit::Rectangle(area(0, 0))).unwrap();
		assert_eq!(
			first,
			Step::Mark {
				change: MarkChange::Raise,
				shape: ClipShape::Rectangle(area(0, 0)),
				reference: 0
			}
		);
		assert_eq!(
			clip.draw_state(),
			DrawState {
				clip_test: true,
				reference: 1,
				alpha_test: true
			}
		);
		let second = clip.apply(ClipEdit::Rectangle(area(5, 5))).unwrap();
		assert!(matches!(
			second,
			Step::Mark {
				change: MarkChange::Raise,
				reference: 1,
				..
			}
		));
		assert_eq!(clip.draw_state().reference, 2);
	}

	/// D30: a clear gives the innermost shape's pixels back to the level below, and at depth 0 the test is off.
	#[test]
	fn a_clear_returns_to_the_outer_clip_and_the_last_one_turns_the_test_off() {
		let mut clip = ClipState::default();
		clip.apply(ClipEdit::Rectangle(area(0, 0)));
		clip.apply(ClipEdit::Rectangle(area(5, 5)));
		let lowered = clip.apply(ClipEdit::Clear).unwrap();
		assert_eq!(
			lowered,
			Step::Mark {
				change: MarkChange::Lower,
				shape: ClipShape::Rectangle(area(5, 5)),
				reference: 2
			}
		);
		assert_eq!(
			clip.draw_state(),
			DrawState {
				clip_test: true,
				reference: 1,
				alpha_test: true
			}
		);
		clip.apply(ClipEdit::Clear);
		assert!(!clip.draw_state().clip_test);
	}

	/// D30 as measured: a set that is never cleared leaves the test on in every later frame, and an extra clear does not undo it; only a balanced
	/// pair does.
	#[test]
	fn an_unpaired_set_leaks_into_the_next_frames_until_a_balanced_pair_runs() {
		let mut clip = ClipState::default();
		clip.apply(ClipEdit::Rectangle(area(600, 200)));
		clip.begin_frame();
		// The depth is 0 again but the test is on, against the stale depth 1; the new frame's marks are empty.
		assert_eq!(
			clip.draw_state(),
			DrawState {
				clip_test: true,
				reference: 1,
				alpha_test: true
			}
		);
		assert_eq!(clip.apply(ClipEdit::Clear), None);
		assert!(clip.draw_state().clip_test);
		clip.apply(ClipEdit::Rectangle(area(0, 0)));
		clip.apply(ClipEdit::Clear);
		assert!(!clip.draw_state().clip_test);
	}

	/// D30: suspend turns the clip test and the alpha test off without changing the depth; resume turns both on.
	#[test]
	fn suspend_and_resume_switch_both_tests() {
		let mut clip = ClipState::default();
		clip.apply(ClipEdit::Rectangle(area(0, 0)));
		clip.apply(ClipEdit::Suspend);
		assert_eq!(
			clip.draw_state(),
			DrawState {
				clip_test: false,
				reference: 1,
				alpha_test: false
			}
		);
		clip.apply(ClipEdit::Resume);
		assert_eq!(
			clip.draw_state(),
			DrawState {
				clip_test: true,
				reference: 1,
				alpha_test: true
			}
		);
	}

	#[test]
	fn a_repaint_does_nothing_at_depth_zero_and_marks_inside_the_current_depth_otherwise() {
		let mut clip = ClipState::default();
		assert_eq!(clip.apply(ClipEdit::Repaint(area(0, 0))), None);
		clip.apply(ClipEdit::Rectangle(area(0, 0)));
		let step = clip.apply(ClipEdit::Repaint(area(2, 2))).unwrap();
		assert!(matches!(
			step,
			Step::Mark {
				change: MarkChange::Raise,
				reference: 0,
				..
			}
		));
		assert_eq!(clip.draw_state().reference, 1);
	}
}
