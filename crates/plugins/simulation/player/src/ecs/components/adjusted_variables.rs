//! The walk and run variables the animation sees.

use pz_actors::logic::movement::SpeedVariables;

/// The walk and run variables the animation sees: the body's variables times the factors of the surroundings (PL-V4, PL-V5, PL-V9).
#[derive(Debug, Clone, Copy, Default)]
pub struct AdjustedVariables(pub SpeedVariables);
