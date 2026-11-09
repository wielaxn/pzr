//! The offsets of the frame, made by recentring on the character.

use crate::ecs::handoffs::value_handoff::value_handoff;
use crate::types::recentred::Recentred;

value_handoff!(
	/// The offsets of the frame, made by recentring on the character.
	RecentredOffsets,
	Recentred
);
