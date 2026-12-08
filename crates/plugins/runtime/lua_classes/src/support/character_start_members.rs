//! What the Lua asks of a character at the start of a game: its look, its sex, the way it faces, its table of mod data and the key ring it is given
//! (spec/sim/live-start.md LS32; spec/sim/player-creation.md PI5).

use pz_actors::body_health::body_state::BodyHealth;
use pz_actors::combat::hit_list::TargetPosture;
use pz_actors::{DeathRecord, DeathReport, DeathReports};
use pz_actors::{CharacterState, MeleeDelay, MeleeTarget};
use pz_actors::placement::Facing;
use pz_data_text::translations::TextArg;
use pz_items::environment::EmptySuffix;
use pz_lua::{Exception, ParamType, Return, Value};

use crate::classes::zombie::core::skinnedmodel::visual::human_visual::CLASS_NAME as HUMAN_VISUAL_CLASS;
use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::character_calls::{inventory, player};
use crate::support::client::class_constants::{identifier_of, identifier_spelling};
use crate::support::client::enum_members::member;
use crate::support::client::state_class::object;
use crate::support::host::fail;
use crate::support::item_creation::make_item_from_text;
use crate::support::params::TEXT;
use crate::support::target::Target;

/// The text of a key ring's name: the forename and the surname go into it.
const KEY_RING_NAME_TEXT: &str = "IGUI_KeyRingName";
/// The class table of the eight compass directions.
const DIRECTIONS_TABLE: &str = "IsoDirections";
/// The names of the compass directions by the sector of the circle, counted from east in the direction of south (a quarter turn is south).
const DIRECTION_NAMES: [&str; 8] = ["E", "SE", "S", "SW", "W", "NW", "N", "NE"];
/// The joypad number of a player who plays with the keyboard.
const NO_JOYPAD: i64 = -1;
/// The key ring a ring constant names when no item of the install matches it.
const PLAIN_KEY_RING: &str = "Base.KeyRing";

// pzr:dev D308 isAsleep answers false: no sleep rule exists to write it (aiming, sneaking and moving are the player plugin's, read from the character's state)
/// Adds the members to `IsoGameCharacter`.
pub fn character_start_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getHumanVisual", &[], "HumanVisual", |_| Ok(object(HUMAN_VISUAL_CLASS, 0)))
		.method("isFemale", &[], "boolean", |c| {
			Ok(Return::Bool(c.host.client().survivor.borrow().female))
		})
		.method("getDir", &[], "IsoDirections", |c| {
			let facing: Facing = c.host.world()?.part(player(c)?).map_err(fail)?;
			Ok(member(c.lua(), DIRECTIONS_TABLE, direction_name(facing.0)))
		})
		.method("getModData", &[], "KahluaTable", |c| {
			let table = c.host.character_mod_data(c.lua(), player(c)?)?;
			Ok(Return::Value(Value::Table(table)))
		})
		.method("createKeyRing", &[ParamType::Object], "void", create_key_ring)
		.method("isCheatSet", &[TEXT], "boolean", |_| Ok(Return::Bool(false)))
		.method("getZombieKills", &[], "int", |c| Ok(Return::Int(i64::from(body_of(c)?.zombie_kills))))
		.method("getHoursSurvived", &[], "double", |c| Ok(Return::Double(body_of(c)?.hours_survived)))
		.method("getTorchStrength", &[], "float", |_| Ok(Return::Float(0.0)))
		.method("getJoypadBind", &[], "int", |_| Ok(Return::Int(NO_JOYPAD)))
		.method("isInvPageDirty", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("isInvisible", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("isGodMod", &[], "boolean", |c| {
			Ok(Return::Bool(c.host.world()?.runner.world.get::<&pz_actors::GodMode>(player(c)?).is_ok()))
		})
		.method("setGodMod", &[ParamType::Boolean], "void", set_god_mode)
		.method("isZombie", &[], "boolean", |c| {
			let character = player(c)?;
			Ok(Return::Bool(c.host.world()?.runner.world.get::<&pz_actors::ZombieKind>(character).is_ok()))
		})
		// weapon-melee WM16 (d): true for a character lying on the floor (a crawler, a knocked-down zombie)
		.method("isOnFloor", &[], "boolean", |c| {
			let posture = c.host.world()?.part::<MeleeTarget>(player(c)?).map(|target| target.posture);
			Ok(Return::Bool(posture.is_ok_and(TargetPosture::is_on_the_floor)))
		})
		// weapon-melee WM16 (d): the size of the character's last hit list, 0 before any attack
		.method("getLastHitCount", &[], "int", |c| {
			let counts = c.host.client().last_hit_counts.borrow();
			Ok(Return::Int(counts.get(&player(c)?).copied().unwrap_or(0)))
		})
		.method("isDead", &[], "boolean", |c| Ok(Return::Bool(is_dead(c)?)))
		.method("isAlive", &[], "boolean", |c| Ok(Return::Bool(!is_dead(c)?)))
		.method("isOnKillDone", &[], "boolean", |c| Ok(Return::Bool(death_of(c)?.kill_done)))
		.method("isOnDeathDone", &[], "boolean", |c| Ok(Return::Bool(death_of(c)?.death_done)))
		.method("Kill", &[ParamType::Object], "void", kill)
		.method("die", &[], "void", die)
		.method("isAsleep", &[], "boolean", |c| Ok(Return::Bool(state_of(c)?.asleep)))
		.method("isAiming", &[], "boolean", |c| Ok(Return::Bool(state_of(c)?.aiming)))
		.method("isInitiateAttack", &[], "boolean", |c| Ok(Return::Bool(state_of(c)?.initiate_attack)))
		.method("isAttackStarted", &[], "boolean", |c| Ok(Return::Bool(state_of(c)?.attack_started)))
		.method("isPerformingAttackAnimation", &[], "boolean", |c| Ok(Return::Bool(state_of(c)?.attack_started)))
		.method("isDoShove", &[], "boolean", |c| Ok(Return::Bool(state_of(c)?.do_shove)))
		.method("isDoStomp", &[], "boolean", |c| Ok(Return::Bool(state_of(c)?.do_stomp)))
		.method("getMeleeDelay", &[], "float", |c| {
			let delay: MeleeDelay = c.host.world()?.runner.resources.read::<MeleeDelay>().map_or(MeleeDelay(0.0), |delay| *delay);
			Ok(Return::Float(delay.0))
		})
		.method("isSneaking", &[], "boolean", |c| Ok(Return::Bool(state_of(c)?.sneaking)))
		.method("isPlayerMoving", &[], "boolean", |c| Ok(Return::Bool(state_of(c)?.moving)))
		.method("isRunning", &[], "boolean", |c| Ok(Return::Bool(state_of(c)?.running)))
}

/// The death record of the character: a character with no body answers as alive.
fn death_of(c: &Ctx<'_, '_>) -> Result<DeathRecord, Exception> {
	let character = player(c)?;
	Ok(c.host.world()?.part::<BodyHealth>(character).map(|body| body.death).unwrap_or_default())
}

/// The body of the character, as it stands; a character with no body reads as a new one.
fn body_of(c: &Ctx<'_, '_>) -> Result<BodyHealth, Exception> {
	let character = player(c)?;
	Ok(c.host.world()?.part::<BodyHealth>(character).unwrap_or_default())
}

/// The dead test every reader uses: the record says so, or the character's state does.
fn is_dead(c: &Ctx<'_, '_>) -> Result<bool, Exception> {
	Ok(death_of(c)?.dead || state_of(c)?.dead)
}

// pzr:ext D1709 setGodMod changes nothing in a game that was not started with -debug, as the stock's does not
/// `setGodMod(on)`: the character is not hurt while it is on, in a game started with `-debug` only.
fn set_god_mode(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	if !c.host.client().debug.mode() {
		return Ok(Return::Void);
	}
	let character = player(c)?;
	let on = matches!(c.value_arg(0), Some(Value::Bool(true)));
	let mut world = c.host.world_mut()?;
	let entities = &mut world.runner.world;
	if on {
		entities.insert_one(character, pz_actors::GodMode).map_err(fail)?;
	} else {
		let _ = entities.remove_one::<pz_actors::GodMode>(character);
	}
	Ok(Return::Void)
}

/// `Kill(killer)`: the kill call: the killer is stored, health and body health are 0, and the death reports follow (spec player-death PE3). A script-made
/// character has no state machine: its body waits for `die`.
fn kill(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let character = player(c)?;
	let killer = match c.target_arg(0)? {
		Some(Target::Player(killer)) => Some(killer),
		_ => None,
	};
	let mut world = c.host.world_mut()?;
	let ran = world
		.change_part(character, |body: &mut BodyHealth| {
			body.overall = 0.0;
			body.death.attacked_by = killer.or(body.death.attacked_by);
			body.death.kill()
		})
		.map_err(fail)?;
	if ran {
		if let Some(mut reports) = world.runner.resources.write::<DeathReports>() {
			reports.push(DeathReport::Killed {
				character,
				killer,
			});
		}
	}
	Ok(Return::Void)
}

/// `die()`: the death call: the character lies on the floor and its body is made at the next update (spec player-death PE5).
fn die(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let character = player(c)?;
	c.host
		.world_mut()?
		.change_part(character, |body: &mut BodyHealth| body.death.lying = true)
		.map_err(fail)?;
	Ok(Return::Void)
}

/// What the character is doing now; a character that no plugin writes the state of (a script-made one) is doing nothing.
pub fn state_of(c: &Ctx<'_, '_>) -> Result<CharacterState, Exception> {
	let character = player(c)?;
	Ok(c.host.world()?.part(character).unwrap_or_default())
}

/// The compass direction an angle (east 0, a quarter turn south) points at.
fn direction_name(angle: f64) -> &'static str {
	let sector = (angle / std::f64::consts::FRAC_PI_4).round() as i32;
	DIRECTION_NAMES[sector.rem_euclid(DIRECTION_NAMES.len() as i32) as usize]
}

// pzr:dev D304 a key ring constant names its item by its name without the underscores and the case (the table of constants to items is not specified)
/// The item type a key ring constant (`ItemKey.Container.KEY_RING_EIGHT_BALL`) stands for: the key ring item whose name reads the same without the
/// underscores and the case.
fn key_ring_type(
	c: &Ctx<'_, '_>,
	constant: &Value,
) -> String {
	let Some(name) = identifier_of(c.lua(), constant) else {
		return PLAIN_KEY_RING.to_owned();
	};
	let wanted = identifier_spelling(name.rsplit('.').next().unwrap_or(&name));
	let items = c.host.client().items.borrow();
	(0..items.script_count())
		.filter_map(|at| items.script(at))
		.map(|script| script.full_type())
		.find(|full_type| {
			let short = full_type.rsplit('.').next().unwrap_or(full_type);
			full_type.starts_with("Base.KeyRing") && identifier_spelling(short) == wanted
		})
		.unwrap_or_else(|| PLAIN_KEY_RING.to_owned())
}

// pzr:dev D300 the key ring is empty: the 40 percent house key of the start building is not made (no building keys exist yet)
/// `createKeyRing(ring)`: makes the key ring of that kind, names it after the character and puts it in the inventory.
fn create_key_ring(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let character = player(c)?;
	let constant = c.value_arg(0).ok_or_else(|| fail("the key ring kind is missing"))?;
	let full_type = key_ring_type(c, &constant);
	let item = make_item_from_text(c, &full_type, EmptySuffix::Allowed)?
		.ok_or_else(|| fail(format!("no key ring item {full_type}")))?;
	let name = {
		let (forename, surname) = {
			let fields = c.host.client().survivor.borrow();
			(fields.forename.clone(), fields.surname.clone())
		};
		let args = [TextArg::Text(forename), TextArg::Text(surname)];
		c.host.client().texts.borrow().get_text_or_null(KEY_RING_NAME_TEXT, &args)
	};
	let container = inventory(c, character)?;
	let mut world = c.host.world_mut()?;
	let mut items = world.items_mut();
	if let Some(name) = name {
		items.item_mut(item).fields_mut().set_name(name);
	}
	items.add_item(container, item);
	Ok(Return::Void)
}
