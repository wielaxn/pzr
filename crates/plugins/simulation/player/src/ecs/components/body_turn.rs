//! The body angle the step follows.

use crate::logic::turning::BodyAngle;

/// The body angle the step follows (PL-T). The facing the rules read is `pz_actors::placement::Facing`, which is set to the target
/// at once (PL-T6).
#[derive(Debug, Clone, Copy)]
pub struct BodyTurn(pub BodyAngle);
