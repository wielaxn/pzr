//! The shown pan after this update's move (P2).

use crate::ecs::handoffs::value_handoff::value_handoff;

value_handoff!(
	/// The shown pan after this update's move (P2).
	PanMoved,
	(i32, i32)
);
