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

/// The item store and the update pacing, which the systems of the fights read through this crate.
pub use pz_items::inventory::ItemStore;
pub use pz_time::UpdatePacing;
pub use ecs::components::action_body::ActionBody;
pub use ecs::components::action_stack::ActionStack;
pub use ecs::components::already_read_pages::AlreadyReadPages;
pub use ecs::components::attached_items::AttachedItems;
pub use ecs::components::character::{
	CarryState, CharacterBundle, CharacterSpec, DEFAULT_CARRY_FACTOR, Inventory, Surroundings,
	capacity_traits, new_character,
};
pub use ecs::components::character_state::CharacterState;
pub use ecs::components::character_variables::{
	ActionVariableChange, CharacterVariables, ScriptVariable,
};
pub use ecs::components::reported_action_events::ReportedActionEvents;
pub use ecs::components::god_mode::GodMode;
pub use ecs::components::local_player::LocalPlayer;
pub use ecs::components::melee_target::MeleeTarget;
pub use ecs::components::path_goal::{PathGoal, PathProgress, PathTarget};
pub use ecs::components::player_kind::PlayerKind;
pub use ecs::components::window_climb::WindowClimb;
pub use ecs::components::window_task::{WindowTask, WindowTaskKind};
pub use ecs::components::zombie_clothes::ZombieClothes;
pub use ecs::components::state_name::StateName;
pub use ecs::components::zombie_kind::ZombieKind;
pub use ecs::components::known_traits::KnownTraits;
pub use ecs::components::skills::Skills;
pub use ecs::plugin::ActorsPlugin;
pub use ecs::resources::action_events::{ActionEvent, ActionEvents};
pub use ecs::resources::attack_reports::{AttackReport, AttackReports, StruckObject};
pub use ecs::resources::bare_hands::BareHandsWeapon;
pub use ecs::resources::bites_taken::{BiteTaken, BitesTaken};
pub use ecs::resources::damage_events::DamageEvents;
pub use ecs::resources::death_reports::{DeathReport, DeathReports};
pub use logic::death::record::DeathRecord;
pub use ecs::resources::melee_delay::MeleeDelay;
pub use ecs::resources::noises_made::{NoiseMade, NoisesMade};
pub use ecs::resources::options::{OptionSource, SimOptions};
pub use ecs::resources::player_bodies::{PlayerBodies, PlayerBodyFacts};
pub use ecs::resources::tunables::{SimTunables, TableLookup, TunablesError};
pub use ecs::resources::weapon_hits::{HitReport, WeaponHits};
pub use ecs::resources::window_flips::WindowFlips;
pub use ecs::resources::zombie_dressing::ZombieDressing;
pub use logic::combat::CombatConfig;
pub use logic::movement::MovementQuirks;
pub use logic::timed_action::{
	ActionId, ActionSettings, EngineAction, HandModel, HandOverride, InputFacts, StopCall,
	input_stop_calls,
};
pub use logic::{
	body_health, body_parts, death, body_rates, carrying, combat, creation, drinking, eating, experience, experience_award, extra_stats, looks, moodles,
	movement, perks, placement, stats, trait_exclusions, traits, tunables, zombie_attack,
};
