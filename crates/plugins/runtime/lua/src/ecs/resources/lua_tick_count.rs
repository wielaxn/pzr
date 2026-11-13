//! The number `OnTickEvenPaused` and `OnTick` carry.

/// The updates the game has run, counted by the tick event of each: the argument of `OnTickEvenPaused` and `OnTick` (spec/sim/live-start.md LS21).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct LuaTickCount(pub u64);
