//! What the frame trace says about the pose a frame drew: how far the bones moved since the pose of the frame before (the trace's `pose_step`).
//! The trace is the harness's view of a run; nothing here changes what is drawn.

use pz_render_shared::character_model::BodyPose;

/// The pose the last frame drew and how far it was from the one before.
#[derive(Debug, Default)]
pub struct DrawnPoseTrace {
	last: Option<BodyPose>,
	step: Option<f32>,
}

impl DrawnPoseTrace {
	/// Takes the pose this frame draws.
	pub fn after_frame(
		&mut self,
		drawn: Option<BodyPose>,
	) {
		self.step = match (&self.last, &drawn) {
			(Some(last), Some(drawn)) => drawn.distance_from(last),
			_ => None,
		};
		self.last = drawn;
	}

	/// The trace's note for the frame: `pose_step=<distance>`; nothing for a frame without a step.
	pub fn note(&self) -> Option<String> {
		self.step.map(|step| format!("pose_step={step:.6}"))
	}
}
