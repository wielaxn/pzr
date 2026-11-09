//! What the pan does in one update.

/// P1: what the pan does this update.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PanCommand {
	/// Moves toward `target` by the fraction `0.6875 * zoom * seconds` of the remaining distance.
	ApproachFraction {
		target: (f32, f32),
	},
	/// Moves toward the centre by `6.875 * seconds * strength` of the remaining distance (1 for the plain return).
	ReturnToCentre {
		strength: f32,
	},
	/// P7: moves toward `target` at a fixed length per update, by integer parts.
	ApproachAtSpeed {
		target: (f32, f32),
		near_picture_edge: bool,
	},
}

impl PanCommand {
	/// The plain return to the centre.
	pub const RETURN: PanCommand = PanCommand::ReturnToCentre {
		strength: 1.0,
	};
}
