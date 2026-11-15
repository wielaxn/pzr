//! The names the shipped action classes call (spec/sim/timed-actions.md "Engine surface"), through the Lua API with the install's item scripts. Skipped
//! when the install is not available.

mod sim_lua;

use sim_lua::{Inputs, engine};

const SETUP: &str = r#"
local player = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), 10781, 9769, 0)
local square = getCell():getGridSquare(10781, 9769, 0)
local function item(name, w) local it = instanceItem(name) if w then it:setActualWeight(w) end return it end
"#;

fn run(scenario: &str) -> Option<String> {
	let Ok(inputs) = Inputs::with_items() else {
		eprintln!("skipped: the install's item scripts are not available");
		return None;
	};
	let engine = engine(&inputs).expect("the engine starts");
	let source = format!("{SETUP}\n{scenario}");
	let results = engine.lua.eval(&source, "=timed-action-names").unwrap_or_else(|e| panic!("{e}"));
	results.into_iter().next().and_then(|value| value.as_text())
}

#[test]
fn an_item_added_to_a_floor_lies_there_weighs_there_and_can_be_taken_off_again() {
	let Some(seen) = run("local out = {}
		 local nails = item('Base.Nails', 0.5)
		 local hammer = item('Base.Hammer')
		 out[#out + 1] = square:getTotalWeightOfItemsOnFloor()
		 local back = square:AddWorldInventoryItem(nails, 0.25, 0.75, 0)
		 out[#out + 1] = tostring(back == nails) .. tostring(nails:getWorldItem() ~= nil)
		 square:AddWorldInventoryItem(hammer, 0.5, 0.5, 0, false)
		 out[#out + 1] = square:getTotalWeightOfItemsOnFloor()
		 square:removeWorldObject(nails:getWorldItem())
		 out[#out + 1] = tostring(nails:getWorldItem()) .. ' ' .. square:getTotalWeightOfItemsOnFloor()
		 hammer:getWorldItem():removeFromWorld()
		 out[#out + 1] = square:getWorldObjects():size()
		 return table.concat(out, ' ')")
	else {
		return;
	};
	assert_eq!(seen, "0 truetrue 2 nil 1.5 0");
}

#[test]
fn the_square_questions_answer_for_open_ground() {
	let Some(seen) = run("local other = getCell():getGridSquare(10782, 9769, 0)
		 local far = getCell():getGridSquare(10790, 9769, 0)
		 return table.concat({tostring(square:TreatAsSolidFloor()), tostring(square:isSolid()), tostring(square:isSolidTrans()),
			 tostring(square:isBlockedTo(other)), tostring(square:isWindowTo(other)), tostring(square:HasStairs()),
			 tostring(square:isSameStaircase(10781, 9769, 0)), tostring(square:canReachTo(other)), tostring(square:isAdjacentTo(other)),
			 tostring(square:isAdjacentTo(far)), square:getApparentZ(0.5, 0.5)}, ' ')")
	else {
		return;
	};
	assert_eq!(seen, "true false false false false false false true true false 0");
}

#[test]
fn an_item_reads_the_script_values_the_action_classes_ask_for() {
	let Some(seen) = run("local hammer, torch, book, nails = item('Base.Hammer'), item('Base.Torch'), item('Base.BookCarpentry1'), item('Base.Nails')
		 return table.concat({tostring(hammer:getSwingAnim()), tostring(torch:canBeActivated()), tostring(nails:canBeActivated()),
			 tostring(book:getSkillTrained()), book:getLvlSkillTrained(), nails:getEatTime(),
			 tostring(nails:getEquipSound()), tostring(nails:IsClothing()), tostring(hammer:IsFood()), tostring(torch:IsDrainable()),
			 tostring(nails:getCustomMenuOption())}, ' ')")
	else {
		return;
	};
	assert_eq!(seen, "Bat true false Carpentry 1 0 nil false false true nil");
}

#[test]
fn an_item_keeps_its_job_text_its_pages_and_its_switch() {
	let Some(seen) = run("local book, torch = item('Base.BookCarpentry1'), item('Base.Torch')
		 book:setJobType('Reading') book:setAlreadyReadPages(12) torch:setActivated(true)
		 return table.concat({book:getJobType(), book:getAlreadyReadPages(), tostring(torch:isActivated()), tostring(book:isActivated())}, ' ')")
	else {
		return;
	};
	assert_eq!(seen, "Reading 12 true false");
}

#[test]
fn a_bag_is_found_in_the_chain_of_the_container_it_lies_in_and_the_room_test_rounds_half_up() {
	let Some(seen) = run("local outer, inner = item('Base.Bag_Schoolbag'), item('Base.Bag_Schoolbag')
		 outer:getInventory():AddItem(inner)
		 local nails = item('Base.Nails')
		 inner:getInventory():AddItem(nails)
		 return table.concat({tostring(ItemContainer.chainContainsContainingItem(inner:getInventory(), outer:getID())),
			 tostring(ItemContainer.chainContainsContainingItem(inner:getInventory(), inner:getID())),
			 tostring(ItemContainer.chainContainsContainingItem(outer:getInventory(), inner:getID())),
			 tostring(ItemContainer.chainContainsContainingItem(outer:getInventory(), nails:getID())),
			 string.format('%.2f', ItemContainer.floatingPointCorrection(0.125)), ItemContainer.floatingPointCorrection(1.0)}, ' ')")
	else {
		return;
	};
	assert_eq!(seen, "true true false false 0.13 1");
}

#[test]
fn the_network_notices_do_nothing_in_single_player() {
	let Some(seen) = run("sendEquip(player) sendAddItemToContainer(player:getInventory(), item('Base.Nails')) syncItemFields(player, item('Base.Nails'))
		 sendServerCommand(player, 'm', 'c', {}) sendPlayerEffects(player)
		 return createItemTransaction(player, {}, player:getInventory(), player:getInventory())")
	else {
		return;
	};
	assert_eq!(seen, "0");
}
