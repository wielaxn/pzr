//! What the new-game step makes of the description the screens built: the skill levels the traits and the profession give, the weight the
//! traits set, and the recipes that a level unlocks (spec/sim/player-creation.md PS3 to PS6). Pure rules: the caller applies the results to
//! the character and fires the level events between the steps.

pub mod auto_learn;
pub mod skill_plan;
pub mod start_weight;
