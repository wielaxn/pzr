//! What every character shares,.
//!
//! - [`logic`]: the pure rules, the body statistics and how they change, moodles,
//!   skills and experience, traits, carrying capacity, injuries, the speed variables, the combat numbers, looks and placement. The
//!   modules keep their old paths below (`pz_actors::placement::Position`), so every reader reads the same way.
//! - [`ecs`]: [`ActorsPlugin`], the components of a character (the body, the moodles, the skills, the inventory, the injuries, the
//!   movement variables), the resources the rules read ([`SimOptions`], [`SimTunables`], [`CombatConfig`], [`MovementQuirks`]) and the
//!   systems of the Characters and Movement stages, one rule each.
//! - [`headless`]: a host that runs the plugins without a window, for the engine harnesses and tests.
//!
//! Not specified yet and so not here: temperature and clothing, sleep, the Bad Smell moodle, endurance recovery, the pain,
//! hypothermia and windchill moodles.

pub mod ecs;
pub mod headless;
pub mod logic;

pub use ecs::components::action_body::ActionBody;
pub use ecs::components::action_stack::ActionStack;
pub use ecs::components::already_read_pages::AlreadyReadPages;
pub use ecs::components::character::{
	CarryState, CharacterBundle, CharacterSpec, DEFAULT_CARRY_FACTOR, Inventory, Surroundings,
	capacity_traits, new_character,
};
pub use ecs::components::character_state::CharacterState;
pub use ecs::components::character_variables::{
	ActionVariableChange, CharacterVariables, ScriptVariable,
};
pub use ecs::components::reported_action_events::ReportedActionEvents;
pub use ecs::components::local_player::LocalPlayer;
pub use ecs::components::path_goal::{PathGoal, PathProgress, PathTarget};
pub use ecs::components::player_kind::PlayerKind;
pub use ecs::components::window_climb::WindowClimb;
pub use ecs::components::window_task::{WindowTask, WindowTaskKind};
pub use ecs::components::zombie_kind::ZombieKind;
pub use ecs::components::skills::Skills;
pub use ecs::plugin::ActorsPlugin;
pub use ecs::resources::options::{OptionSource, SimOptions};
pub use ecs::resources::tunables::{SimTunables, TableLookup, TunablesError};
pub use ecs::resources::window_flips::WindowFlips;
pub use logic::combat::CombatConfig;
pub use logic::movement::MovementQuirks;
pub use logic::timed_action::{
	ActionId, ActionSettings, EngineAction, HandModel, HandOverride, InputFacts, StopCall,
	input_stop_calls,
};
pub use logic::{
	body_parts, body_rates, carrying, combat, creation, drinking, eating, experience, extra_stats, looks, moodles,
	movement, perks, placement, stats, trait_exclusions, traits, tunables,
};
