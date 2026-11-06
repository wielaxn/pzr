//! The clock the state machines run on.

/// Milliseconds on a clock chosen by the caller. Only differences matter; the first call decides the origin
/// (spec raknet-transport: times are on the sender's own clock with an arbitrary origin).
pub type Millis = u64;
