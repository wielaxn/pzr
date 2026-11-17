//! The sim API through Lua, one call at a time: the pieces the case runner relies on, and the stale-handle rule over
//! the world's entities. Needs no game files (items are not made here).

mod sim_lua;

use pz_entities::hecs::Entity;
use pz_lua::Value;
use sim_lua::{Inputs, engine};

fn eval(source: &str) -> Vec<Value> {
	let engine = engine(&Inputs::without_items()).expect("the engine starts");
	engine.lua.eval(source, "=smoke").unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn a_player_has_stats_that_move_with_its_update() {
	let results = eval(
		"local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), 10781, 9769, 0)
		 local stats = p:getStats()
		 local before = stats:get(CharacterStat.HUNGER)
		 p:update()
		 return before, stats:get(CharacterStat.HUNGER) > before",
	);
	assert_eq!(results[0].as_number(), Some(0.0));
	assert_eq!(results[1].as_bool(), Some(true));
}

#[test]
fn the_same_object_is_equal_to_itself() {
	let results = eval(
		"local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), 1, 1, 0)
		 return p:getStats() == p:getStats(), p:getInventory() == p:getInventory(), p:getStats() == p:getXp()",
	);
	let flags: Vec<_> = results.iter().map(|v| v.as_bool()).collect();
	assert_eq!(flags, [Some(true), Some(true), Some(false)]);
}

#[test]
fn a_clock_and_multiplier_written_by_a_script_are_read_back() {
	let results = eval(
		"local gt = getGameTime()
		 gt:setNightsSurvived(3)
		 gt:setTimeOfDay(13.5)
		 gt:setMultiplier(1.0)
		 gt:setMultiplier(4.5 / gt:getMultiplier())
		 return gt:getWorldAgeHours(), gt:getMultiplier(), gt:getMinutesPerDay()",
	);
	assert_eq!(results[0].as_number(), Some(78.5));
	assert_eq!(results[1].as_number(), Some(4.5));
	assert_eq!(results[2].as_number(), Some(90.0));
}

#[test]
fn an_option_written_through_its_object_is_read_back_and_an_unknown_one_is_nil() {
	let results = eval(
		"local option = getSandboxOptions():getOptionByName('StatsDecrease')
		 local before = option:getValue()
		 option:setValue(5)
		 return before, option:getValue(), getSandboxOptions():getOptionByName('NoSuchOption') == nil",
	);
	assert_eq!(results[0].as_number(), Some(3.0));
	assert_eq!(results[1].as_number(), Some(5.0));
	assert_eq!(results[2].as_bool(), Some(true));
}

#[test]
fn an_enum_member_prints_as_its_name() {
	let results = eval(
		"return tostring(CharacterStat.HUNGER), tostring(Perks.Aiming), tostring(MoodleType.HEAVY_LOAD)",
	);
	let names: Vec<_> = results.iter().map(|v| v.as_text()).collect();
	assert_eq!(
		names,
		[Some("HUNGER".to_owned()), Some("Aiming".to_owned()), Some("HEAVY_LOAD".to_owned())]
	);
}

#[test]
fn a_character_that_left_the_world_is_a_stale_handle_error_and_is_logged() {
	let engine = engine(&Inputs::without_items()).expect("the engine starts");
	engine
		.lua
		.exec(
			"player = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), 1, 1, 0)
			 stats = player:getStats()",
			"=setup",
		)
		.expect("setup runs");
	let Value::Object(object) = engine.lua.eval("return player", "=player").unwrap().remove(0)
	else {
		panic!("player is an object");
	};
	let character = Entity::from_bits(object.bits.raw).expect("an entity handle");
	engine.world.borrow_mut().runner.world.despawn(character).expect("the character leaves");
	let error = engine
		.lua
		.exec("stats:get(CharacterStat.HUNGER)", "=stale")
		.expect_err("a view of a character that is gone is refused");
	assert!(error.message().contains("stale"), "{}", error.message());
	assert!(!engine.log.borrow().is_empty(), "the refusal is also logged");
}

/// A character who has not exercised: every regularity and stiffness reads 0 and the regularity map is empty (measured on the stock with a new character), so the
/// Fitness window can divide by a regularity and show a stiffness.
#[test]
fn a_character_who_has_not_exercised_reads_zero_regularity_and_stiffness() {
	let results = eval(
		"local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), 1, 1, 0)
		 local fitness = p:getFitness()
		 return fitness:getRegularity('squats'), fitness:getCurrentExeStiffnessTimer('arms'), fitness:getCurrentExeStiffnessInc('legs'),
		        fitness:getRegularityMap():size()",
	);
	let numbers: Vec<_> = results.iter().map(|v| v.as_number()).collect();
	assert_eq!(numbers, [Some(0.0), Some(0.0), Some(0.0), Some(0.0)]);
}
