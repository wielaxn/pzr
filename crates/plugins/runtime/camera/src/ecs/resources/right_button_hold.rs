//! How long the right mouse button has been down, for the aim input's delay.

/// Seconds of real time the right mouse button has been down as of the last camera frame, `None` while it is up (spec camera P3a).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RightButtonHold(pub Option<f32>);
