//! The zoom reported after this frame's step (Z3, Z9).

use crate::ecs::handoffs::value_handoff::value_handoff;

value_handoff!(
	/// The zoom reported after this frame's step (Z3, Z9).
	ZoomMoved,
	f32
);
