use pz_ui::{DrawItem, Quad, UiFrame};

use super::clip_state::ClipState;
use super::step::Step;

/// The draw list of a frame as the painter runs it: the quads in call order and the steps over them. Quads that follow each other with the same
/// picture and the same clip state are one batch.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FramePlan {
	pub quads: Vec<Quad>,
	pub steps: Vec<Step>,
}

/// Plans a frame. `clip` is the clip as the last frame left it and is left as this frame ends (the clip test outlives the frame).
pub fn plan_frame(
	frame: &UiFrame,
	clip: &mut ClipState,
) -> FramePlan {
	clip.begin_frame();
	let mut plan = FramePlan::default();
	for item in &frame.items {
		match item {
			DrawItem::Quad(quad) => add_quad(&mut plan, quad, clip),
			DrawItem::Clip(edit) => {
				if let Some(step) = clip.apply(*edit) {
					plan.steps.push(step);
				}
			}
		}
	}
	plan
}

/// Appends a quad to the batch before it when it draws under the same picture and state, else starts a batch.
fn add_quad(
	plan: &mut FramePlan,
	quad: &Quad,
	clip: &ClipState,
) {
	let state = clip.draw_state();
	let index = plan.quads.len();
	plan.quads.push(*quad);
	if let Some(Step::Quads {
		picture,
		state: batch_state,
		quads,
	}) = plan.steps.last_mut()
		&& *picture == quad.picture
		&& *batch_state == state
	{
		quads.end = index + 1;
		return;
	}
	plan.steps.push(Step::Quads {
		picture: quad.picture,
		state,
		quads: index..index + 1,
	});
}

#[cfg(test)]
mod tests {
	use pz_assets::PictureId;
	use pz_ui::{ClipEdit, PixelRect};

	use super::*;
	use crate::plan::step::MarkChange;

	fn quad(picture: Option<u32>) -> Quad {
		Quad {
			corners: [[0.0; 2]; 4],
			uvs: [[0.0; 2]; 4],
			colour: [255; 4],
			picture: picture.map(PictureId),
		}
	}

	fn frame(items: Vec<DrawItem>) -> UiFrame {
		UiFrame {
			items,
		}
	}

	/// Quads of one picture that follow each other are one batch; another picture, or a change of the clip between them, starts another.
	#[test]
	fn neighbouring_quads_of_one_picture_and_state_are_one_batch() {
		let rect = PixelRect {
			x: 0,
			y: 0,
			width: 5,
			height: 5,
		};
		let items = vec![
			DrawItem::Quad(quad(Some(1))),
			DrawItem::Quad(quad(Some(1))),
			DrawItem::Quad(quad(None)),
			DrawItem::Clip(ClipEdit::Rectangle(rect)),
			DrawItem::Quad(quad(None)),
			DrawItem::Quad(quad(None)),
			DrawItem::Clip(ClipEdit::Clear),
			DrawItem::Quad(quad(None)),
		];
		let plan = plan_frame(&frame(items), &mut ClipState::default());
		assert_eq!(plan.quads.len(), 6);
		let batches: Vec<_> = plan
			.steps
			.iter()
			.map(|step| match step {
				Step::Quads {
					quads,
					state,
					..
				} => format!("quads {}..{} test {}", quads.start, quads.end, state.clip_test),
				Step::Mark {
					change,
					..
				} => format!("mark {}", matches!(change, MarkChange::Raise)),
			})
			.collect();
		assert_eq!(
			batches,
			[
				"quads 0..2 test false",
				"quads 2..3 test false",
				"mark true",
				"quads 3..5 test true",
				"mark false",
				"quads 5..6 test false",
			]
		);
	}

	/// The clip test is kept from frame to frame: a leaked set makes every quad of the next frame draw under a test nothing passes.
	#[test]
	fn the_clip_outlives_the_frame() {
		let rect = PixelRect {
			x: 0,
			y: 0,
			width: 5,
			height: 5,
		};
		let mut clip = ClipState::default();
		plan_frame(&frame(vec![DrawItem::Clip(ClipEdit::Rectangle(rect))]), &mut clip);
		let next = plan_frame(&frame(vec![DrawItem::Quad(quad(None))]), &mut clip);
		match &next.steps[0] {
			Step::Quads {
				state,
				..
			} => assert!(state.clip_test && state.reference == 1),
			other => panic!("{other:?}"),
		}
	}
}
