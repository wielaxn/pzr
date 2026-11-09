//! Which input moves the pan this update and what it asks for (P1).

use crate::ecs::handoffs::value_handoff::value_handoff;
use crate::types::pan_command::PanCommand;

value_handoff!(
	/// Which input moves the pan this update and what it asks for (P1).
	ChosenPan,
	PanCommand
);
