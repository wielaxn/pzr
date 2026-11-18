//! The animation variables, the hand-model override and the character calls an action makes (spec/sim/timed-actions.md TA11, TA12, TA14, TA19),
//! through the Lua API with plain Lua classes standing for the shipped ones. Needs no game files.

mod sim_lua;

use sim_lua::{Inputs, engine};

const SETUP: &str = r#"
local player = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), 10781, 9769, 0)
local gt = getGameTime()
gt:setMultiplier(1.0)
gt:setMultiplier(1.0 / gt:getMultiplier())
local function action(fields)
	local t = {character = player, maxTime = 3}
	for k, v in pairs(fields or {}) do t[k] = v end
	function t.isValid(self) return true end
	function t.waitToStart(self) return false end
	t.action = LuaTimedActionNew.new(t, player)
	return t
end
local function var(name) return player:getVariableString(name) end
"#;

fn run(scenario: &str) -> String {
	run_with(&Inputs::without_items(), scenario)
}

fn run_with(
	inputs: &Inputs,
	scenario: &str,
) -> String {
	let engine = engine(inputs).expect("the engine starts");
	let source = format!("{SETUP}\n{scenario}");
	let results =
		engine.lua.eval(&source, "=timed-action-animation").unwrap_or_else(|e| panic!("{e}"));
	results.into_iter().next().and_then(|value| value.as_text()).expect("a text result")
}

#[test]
fn an_unset_variable_reads_as_empty_text_and_a_flag_reads_as_true_or_false() {
	let seen = run("player:setVariable('A', true) player:setVariable('B', 'text') player:setVariable('C', false)
		 return '[' .. var('missing') .. '] ' .. var('a') .. ' ' .. var('B') .. ' ' .. var('C') .. ' ' .. tostring(player:getVariableBoolean('a'))");
	assert_eq!(seen, "[] true text false true");
}

#[test]
fn set_action_anim_names_the_animation_and_marks_the_character_as_performing() {
	let seen = run("local t = action()
		 t.action:setActionAnim('Eat')
		 return var('PerformingAction') .. ' ' .. var('IsPerformingAnAction')");
	assert_eq!(seen, "Eat true");
}

#[test]
fn a_character_action_anims_value_is_stored_as_its_name() {
	let seen = run("local t = action()
		 t.action:setActionAnim(CharacterActionAnims.Read)
		 return var('PerformingAction')");
	assert_eq!(seen, "Read");
}

#[test]
fn stop_timed_action_anim_clears_what_the_action_set_and_nothing_else() {
	let seen = run("local t = action()
		 player:setVariable('Other', 'kept')
		 t.action:setAnimVariable('FoodType', 'bottle')
		 t.action:setAnimVariable('Quick', true)
		 t.action:setActionAnim('Drink')
		 t.action:stopTimedActionAnim()
		 return '[' .. var('FoodType') .. '][' .. var('Quick') .. '][' .. var('PerformingAction') .. '] ' .. var('IsPerformingAnAction') .. ' ' .. var('Other')");
	assert_eq!(seen, "[][][] false kept");
}

#[test]
fn the_engine_ends_the_animation_at_perform_and_at_stop_unless_the_action_loops() {
	let seen = run("local out = {}
		 local a = action({maxTime = 1})
		 a.action:setActionAnim('Eat')
		 player:StartAction(a.action)
		 player:update() player:update()
		 out[#out + 1] = var('IsPerformingAnAction')
		 local b = action({maxTime = -1})
		 b.action:setActionAnim('Read')
		 player:StartAction(b.action)
		 out[#out + 1] = var('IsPerformingAnAction')
		 player:StopAllActionQueue()
		 out[#out + 1] = var('IsPerformingAnAction')
		 local c = action({maxTime = 1, loopedAction = true})
		 c.action:setActionAnim('Pour')
		 player:StartAction(c.action)
		 player:update() player:update()
		 out[#out + 1] = var('PerformingAction')
		 return table.concat(out, ' ')");
	assert_eq!(seen, "false true false Pour");
}

#[test]
fn report_event_set_reading_and_set_metabolic_target_answer_and_keep_their_value() {
	let seen = run("player:reportEvent('EventEating')
		 player:setReading(true)
		 local was = tostring(player:isReading())
		 player:setReading(false)
		 player:setMetabolicTarget(Metabolics.LightWork)
		 return was .. ' ' .. tostring(player:isReading())");
	assert_eq!(seen, "true false");
}

#[test]
fn the_weapon_variable_follows_the_hands_and_an_override_of_the_hand_models() {
	let Ok(inputs) = Inputs::with_items() else {
		eprintln!("skipped: the install's item scripts are not available");
		return;
	};
	let seen = run_with(
		&inputs,
		"local out = {}
		 local inv = player:getInventory()
		 local hammer, axe = instanceItem('Base.Hammer'), instanceItem('Base.Axe')
		 inv:AddItem(hammer) inv:AddItem(axe)
		 out[#out + 1] = '[' .. var('Weapon') .. ']'
		 player:setPrimaryHandItem(hammer)
		 out[#out + 1] = var('Weapon')
		 player:setPrimaryHandItem(axe) player:setSecondaryHandItem(axe)
		 out[#out + 1] = var('Weapon')
		 local t = action()
		 t.action:setOverrideHandModelsObject(nil, nil, true)
		 t.action:overrideWeaponType()
		 out[#out + 1] = '[' .. var('Weapon') .. ']'
		 t.action:stopTimedActionAnim()
		 out[#out + 1] = var('Weapon')
		 player:setPrimaryHandItem(nil) player:setSecondaryHandItem(nil)
		 out[#out + 1] = '[' .. var('Weapon') .. ']'
		 return table.concat(out, ' ')",
	);
	assert_eq!(seen, "[] 1handed 2handed [] 2handed []");
}

#[test]
fn the_ranged_flag_the_hand_masks_and_the_punch_flags_follow_the_hands() {
	let Ok(inputs) = Inputs::with_items() else {
		eprintln!("skipped: the install's item scripts are not available");
		return;
	};
	let seen = run_with(
		&inputs,
		"local out = {}
		 local inv = player:getInventory()
		 local rifle, bag, torch = instanceItem('Base.HuntingRifle'), instanceItem('Base.Bag_DuffelBag'), instanceItem('Base.Torch')
		 inv:AddItem(rifle) inv:AddItem(bag) inv:AddItem(torch)
		 local function see()
			out[#out + 1] = var('Weapon') .. '/' .. tostring(player:getVariableBoolean('rangedWeapon')) .. '/' .. var('RightHandMask')
				.. '/' .. var('LeftHandMask') .. '/' .. tostring(player:getVariableBoolean('canShoveWPrimary'))
				.. '/' .. var('canShoveWSecondary')
		 end
		 see()
		 player:setPrimaryHandItem(rifle) player:setSecondaryHandItem(rifle)
		 see()
		 player:setPrimaryHandItem(bag) player:setSecondaryHandItem(bag)
		 see()
		 player:setPrimaryHandItem(rifle) player:setSecondaryHandItem(torch)
		 see()
		 player:setVariable('RightHandMask', 'RaiseHand')
		 see()
		 return table.concat(out, ' ')",
	);
	assert_eq!(
		seen,
		"/false///true/true firearm/true///true/true /false/holdingbagright/HoldingTorchLeft/false/false \
		 handgun/true//HoldingHeavyTorchLeft/true/false handgun/true/RaiseHand/HoldingHeavyTorchLeft/true/false"
	);
}
