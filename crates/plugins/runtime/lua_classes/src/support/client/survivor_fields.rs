//! What the creation screens write into and read back from the survivor description (spec/sim/player-creation.md PF2): the names, the sex, the voice, the
//! profession and the boost map. The clothes the description wears are a worn list of their own (see `SurvivorDesc`), the look is [`HumanLook`](super::human_look::HumanLook).
//! The engine has one shared description stand-in for now (deviation D123), so there is one set of fields.

use pz_actors::experience::ProfessionBoosts;
use pz_lua::Value;

// pzr:dev D123 there is one shared description stand-in, so one set of fields; the stock keeps a set for every description
/// The fields of the description.
#[derive(Clone, Debug, Default)]
pub struct SurvivorFields {
	pub forename: String,
	pub surname: String,
	pub female: bool,
	pub voice_prefix: String,
	pub voice_type: String,
	pub voice_pitch: f64,
	/// The profession object the Lua chose and how it prints, which is how two are compared.
	pub profession: Option<(Value, String)>,
	/// The skill levels the chosen profession boosts (`setProfessionSkills`); the new character's start replaces them (PS3).
	pub boosts: ProfessionBoosts,
}
