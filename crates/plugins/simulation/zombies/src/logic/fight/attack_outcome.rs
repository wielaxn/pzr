//! What came of the attack a zombie is making: not yet decided, the bite landed, or it was stopped.

use crate::logic::fight::bite::BiteVerdict;

/// The component: the outcome of the zombie's latest attack. The animation reads it to play the bite's success or its failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackOutcome {
	/// The attack has begun and its bite is not due yet (or the zombie has not attacked).
	Pending,
	/// The bite landed on the target.
	Landed,
	/// The bite did not land, for this reason.
	Stopped(BiteVerdict),
}
