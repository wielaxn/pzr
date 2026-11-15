//! The engine half of a timed action, pure: the engine action's own numbers and flags, its clock, the rules that end it and the stop calls
//! that stop it (spec/sim/timed-actions.md TA1 to TA10, TA17; player-interaction PJ2, PJ3, PJ5). The Lua object does the game work; this is what
//! the engine owes it.

pub mod action_id;
pub mod ending;
pub mod engine_action;
pub mod hand_override;
pub mod input_stops;
pub mod stop_call;

pub use action_id::ActionId;
pub use ending::{Ending, ending_of};
pub use engine_action::{ActionSettings, EngineAction, NO_MAXIMUM};
pub use hand_override::{HandModel, HandOverride};
pub use input_stops::{InputFacts, input_stop_calls};
pub use stop_call::StopCall;
