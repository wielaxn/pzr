//! What the body remembers from one update to the next (spec injury-medicine D6, D12, M1, I5; player-danger DG11).

use crate::logic::body_health::overall::FULL_OVERALL_HEALTH;
use crate::logic::body_health::zombie_infection::Infection;
use crate::logic::death::record::DeathRecord;

/// The cold the body has, as the debug menus and scenarios set it (the cold itself is not simulated: no rule reads these numbers).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ColdState {
	pub has_a_cold: bool,
	pub catch_a_cold: f32,
	pub strength: f32,
	pub time_to_sneeze_or_cough: i32,
}

/// The body-wide state besides the parts' own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyHealth {
	/// Overall health as the last update or `calculateOverallHealth` left it (P2).
	pub overall: f32,
	/// How many updates the body has had; the Pain moodle is refreshed every 120th (M1).
	pub updates: u32,
	/// D12: how many parts carried a wound that takes health at the end of the previous update.
	pub wounded_parts: u32,
	/// D6, D12: some part bled (a bleeding time above 0 and no bandage) at the end of the previous update.
	pub bleeder_existed: bool,
	/// D16: the character's reduce-infection power; it is used up while it works.
	pub reduce_infection_power: f32,
	/// DG11 (6): what is left of the Food Eaten timer; while above 0 it gives health.
	pub food_eaten_timer: f32,
	/// Whether the body is dead and how far the kill and the death calls have run (player-death PE3).
	pub death: DeathRecord,
	/// The cold the debug calls set.
	// pzr:dev D1735 the cold is not simulated: the numbers the debug calls set are kept and no rule reads them
	pub cold: ColdState,
	/// How many hours of the world the character has lived through (the infection counts in them, the death screen shows them).
	pub hours_survived: f64,
	/// How many zombies the character has killed (the death screen says so).
	pub zombie_kills: u32,
	/// The zombie infection (player-danger DG12).
	pub infection: Infection,
}

impl Default for BodyHealth {
	fn default() -> Self {
		BodyHealth {
			overall: FULL_OVERALL_HEALTH,
			updates: 0,
			wounded_parts: 0,
			bleeder_existed: false,
			reduce_infection_power: 0.0,
			food_eaten_timer: 0.0,
			death: DeathRecord::default(),
			cold: ColdState::default(),
			hours_survived: 0.0,
			zombie_kills: 0,
			infection: Infection::default(),
		}
	}
}
