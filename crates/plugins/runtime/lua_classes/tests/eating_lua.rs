//! What a character does with food, drink, pills and reading through the Lua API (spec: sim/eating.md, sim/fluids-water.md, sim/timed-actions.md TA52,
//! TA53, sim/skills-traits.md X7), with the install's item scripts. Skipped when the install is not available.

mod sim_lua;

use sim_lua::{Inputs, engine};

const SETUP: &str = r#"
local player = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), 10781, 9769, 0)
local stats = player:getStats()
local function stat(name) return string.format('%.4f', stats:get(CharacterStat[name])) end
"#;

fn run(scenario: &str) -> Option<String> {
	let Ok(inputs) = Inputs::with_items() else {
		eprintln!("skipped: the install's item scripts are not available");
		return None;
	};
	let engine = engine(&inputs).expect("the engine starts");
	let source = format!("{SETUP}\n{scenario}");
	let results = engine.lua.eval(&source, "=eating").unwrap_or_else(|e| panic!("{e}"));
	results.into_iter().next().and_then(|value| value.as_text())
}

#[test]
fn half_an_apple_lowers_hunger_and_leaves_half_of_it_in_the_inventory() {
	let Some(seen) = run("local apple = instanceItem('Base.Apple')
		 player:getInventory():AddItem(apple)
		 stats:set(CharacterStat.HUNGER, 0.6)
		 player:Eat(apple, 0.5, false)
		 return table.concat({stat('HUNGER'), tostring(apple:getHungChange()), tostring(player:getInventory():contains(apple)),
			 string.format('%.2f', player:getNutrition():getCalories())}, ' ')")
	else {
		return;
	};
	assert_eq!(seen, "0.5200 -0.07999999821186066 true 847.50");
}

#[test]
fn a_whole_bite_takes_the_food_out_of_the_inventory() {
	let Some(seen) = run("local bread = instanceItem('Base.Bread')
		 player:getInventory():AddItem(bread)
		 player:Eat(bread, 1, false)
		 return tostring(player:getInventory():contains(bread))")
	else {
		return;
	};
	assert_eq!(seen, "false");
}

#[test]
fn a_whole_drink_from_a_bottle_lowers_thirst_and_empties_it() {
	let Some(seen) = run("local bottle = instanceItem('Base.WaterBottle')
		 local fluids = bottle:getFluidContainer()
		 fluids:removeFluid(fluids:getAmount())
		 fluids:addFluid(Fluid.Get('Water'), 0.5)
		 stats:set(CharacterStat.THIRST, 0.8)
		 player:DrinkFluid(bottle, 1.0)
		 return table.concat({stat('THIRST'), tostring(fluids:getAmount())}, ' ')")
	else {
		return;
	};
	assert_eq!(seen, "0.5500 0");
}

#[test]
fn taking_a_pill_uses_up_one_dose() {
	let Some(seen) = run("local pills = instanceItem('Base.Pills')
		 player:getInventory():AddItem(pills)
		 player:getBodyDamage():JustTookPill(pills)
		 return string.format('%.4f', pills:getCurrentUsesFloat())")
	else {
		return;
	};
	assert_eq!(seen, "0.9000");
}

#[test]
fn reading_a_comic_lowers_boredom_unhappiness_and_stress() {
	let Some(seen) = run("local comic = instanceItem('Base.ComicBook')
		 stats:set(CharacterStat.BOREDOM, 60) stats:set(CharacterStat.UNHAPPINESS, 60) stats:set(CharacterStat.STRESS, 0.6)
		 player:ReadLiterature(comic)
		 return table.concat({stat('BOREDOM'), stat('UNHAPPINESS'), stat('STRESS')}, ' ')")
	else {
		return;
	};
	assert_eq!(seen, "30.0000 40.0000 0.4000");
}

#[test]
fn a_skill_multiplier_is_kept_per_skill_and_read_back() {
	let Some(seen) = run("local xp = player:getXp()
		 local before = xp:getMultiplier(Perks.Cooking)
		 addXpMultiplier(player, Perks.Cooking, 2, 0, 10)
		 xp:addXpMultiplier(Perks.Woodwork, 1.5, 0, 10)
		 return table.concat({before, xp:getMultiplier(Perks.Cooking), xp:getMultiplier(Perks.Woodwork), xp:getMultiplier(Perks.Axe)}, ' ')")
	else {
		return;
	};
	assert_eq!(seen, "0 2 1.5 0");
}

#[test]
fn a_multiplier_above_one_scales_a_boosted_addition() {
	let Some(seen) = run("local xp = player:getXp()
		 addXpMultiplier(player, Perks.Cooking, 2, 0, 10)
		 xp:AddXP(Perks.Cooking, 100, false, true, false)
		 return tostring(xp:getXP(Perks.Cooking))")
	else {
		return;
	};
	assert_eq!(seen, "50");
}
