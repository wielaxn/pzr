//! World item objects through Lua (spec `sim/world-containers.md` WC14 to WC16, WC23, `sim/inventory-engine.md` TR5, TR6): where an item added with
//! `AddWorldInventoryItem` lies, what its world object reads back, the order of the square's list and the generator and corpse items.
//!
//! Needs the install's item scripts (the oracle copy named in `.local/config.toml`); without them the tests are skipped.

mod sim_lua;

use pz_lua::Value;
use sim_lua::{Engine, Inputs, engine};

fn started() -> Option<Engine> {
	match Inputs::with_items() {
		Ok(inputs) => Some(engine(&inputs).expect("the engine starts")),
		Err(reason) => {
			eprintln!("skipped: the install's scripts are not available ({reason})");
			None
		}
	}
}

fn text_of(value: &Value) -> String {
	match value {
		Value::Number(n) => {
			format!("{n:.3}").trim_end_matches('0').trim_end_matches('.').to_owned()
		}
		Value::Bool(flag) => flag.to_string(),
		Value::Nil => "nil".to_owned(),
		other => other.as_text().unwrap_or_default(),
	}
}

fn run(
	engine: &Engine,
	body: &str,
) -> Vec<String> {
	let source = "local sq = getCell():getGridSquare(10, 20, 0)\n".to_owned() + body;
	engine
		.lua
		.eval(&source, "=floor")
		.unwrap_or_else(|e| panic!("{e}"))
		.iter()
		.map(text_of)
		.collect()
}

#[test]
fn three_items_added_at_three_offsets_lie_at_those_world_positions() {
	let Some(engine) = started() else {
		return;
	};
	let r = run(
		&engine,
		"local a = sq:AddWorldInventoryItem(instanceItem('Base.Nails'), 0.4, 0.5, 0)
		local b = sq:AddWorldInventoryItem(instanceItem('Base.Hammer'), 0.5, 0.5, 0)
		local c = sq:AddWorldInventoryItem(instanceItem('Base.Apple'), 0.6, 0.5, 0)
		local w = sq:getWorldObjects()
		return w:size(), w:get(0):getWorldPosX(), w:get(1):getWorldPosX(), w:get(2):getWorldPosX(), w:get(0):getWorldPosY(), w:get(2):getWorldPosZ(),
			a:getWorldItem() == w:get(0), b:getWorldItem() == w:get(1), c:getWorldItem():getItem() == c, w:get(0):getSquare() == sq",
	);
	assert_eq!(r, ["3", "10.4", "10.5", "10.6", "20.5", "0", "true", "true", "true", "true"]);
}

#[test]
fn the_type_form_makes_the_item_and_returns_it() {
	let Some(engine) = started() else {
		return;
	};
	let r = run(
		&engine,
		"local item = sq:AddWorldInventoryItem('Base.Nails', 0.3, 0.3, 0.5)
		return item:getFullType(), item:getWorldItem():getWorldPosZ(), sq:getWorldObjects():size(), tostring(item):match('^Base%.Nails:'),
			item:getWorldItem():getName() == item:getName()",
	);
	assert_eq!(r, ["Base.Nails", "0.5", "1", "Base.Nails:", "true"]);
}

#[test]
fn an_offset_of_exactly_zero_is_replaced_by_a_draw_below_one() {
	let Some(engine) = started() else {
		return;
	};
	let r = run(
		&engine,
		"local seen = {}
		for i = 1, 40 do
			local w = sq:AddWorldInventoryItem(instanceItem('Base.Nails'), 0, 0, 0):getWorldItem()
			seen[#seen + 1] = {w:getWorldPosX() - 10, w:getWorldPosY() - 20}
		end
		local inside, distinct = true, {}
		for _, p in ipairs(seen) do
			if p[1] < 0 or p[1] >= 1 or p[2] < 0 or p[2] >= 1 then inside = false end
			distinct[string.format('%.3f', p[1])] = true
		end
		local n = 0 for _ in pairs(distinct) do n = n + 1 end
		return inside, n > 20",
	);
	assert_eq!(r, ["true", "true"]);
}

#[test]
fn the_world_object_flags_and_the_turn_read_back() {
	let Some(engine) = started() else {
		return;
	};
	let r = run(
		&engine,
		"local item = sq:AddWorldInventoryItem(instanceItem('Base.Nails'), 0.5, 0.5, 0)
		local w = item:getWorldItem()
		local before = {w:isIgnoreRemoveSandbox(), w:isExtendedPlacement()}
		w:setIgnoreRemoveSandbox(true) w:setExtendedPlacement(true)
		local turn = item:getWorldZRotation()
		item:setWorldZRotation(90)
		return before[1], before[2], w:isIgnoreRemoveSandbox(), w:isExtendedPlacement(), turn >= 0 and turn < 360, item:getWorldZRotation()",
	);
	assert_eq!(r, ["false", "false", "true", "true", "true", "90"]);
}

#[test]
fn removing_a_world_object_takes_the_item_off_the_square() {
	let Some(engine) = started() else {
		return;
	};
	let r = run(
		&engine,
		"local a = sq:AddWorldInventoryItem(instanceItem('Base.Nails'), 0.4, 0.5, 0)
		local b = sq:AddWorldInventoryItem(instanceItem('Base.Hammer'), 0.5, 0.5, 0)
		sq:removeWorldObject(a:getWorldItem())
		local w = sq:getWorldObjects()
		return w:size(), w:get(0):getItem() == b, a:getWorldItem()",
	);
	assert_eq!(r, ["1", "true", "nil"]);
}

#[test]
fn a_generator_item_makes_a_generator_and_the_type_form_makes_a_plain_item() {
	let Some(engine) = started() else {
		return;
	};
	let r = run(
		&engine,
		"local other = getCell():getGridSquare(11, 20, 0)
		local before = sq:getGenerator()
		sq:AddWorldInventoryItem(instanceItem('Base.Generator'), 0.5, 0.5, 0)
		other:AddWorldInventoryItem('Base.Generator', 0.5, 0.5, 0)
		return before, sq:getGenerator() ~= nil, other:getGenerator(), sq:getWorldObjects():size(), other:getWorldObjects():size()",
	);
	assert_eq!(r, ["nil", "true", "nil", "1", "1"]);
}

#[test]
fn the_drop_time_is_the_world_age_in_hours_when_the_object_was_made() {
	let Some(engine) = started() else {
		return;
	};
	run(
		&engine,
		"getGameTime():setNightsSurvived(3) getGameTime():setTimeOfDay(15.0) sq:AddWorldInventoryItem(instanceItem('Base.Nails'), 0.5, 0.5, 0)",
	);
	let world = engine.world.borrow();
	let now = world.clock().age_hours();
	let lying = world.items().floor_items(pz_items::inventory::FloorSquare {
		x: 10,
		y: 20,
		z: 0,
	});
	assert_eq!(lying.len(), 1);
	assert_eq!(lying[0].drop_time, now);
	assert!(now > 24.0 * 3.0, "three nights and a day have passed");
}

#[test]
fn a_floor_item_highlighted_for_a_player_takes_the_floor_item_colour_and_an_outline_for_that_player() {
	let Some(engine) = started() else {
		return;
	};
	let r = run(
		&engine,
		"local item = sq:AddWorldInventoryItem('Base.Nails', 0.3, 0.3, 0)
		local w = item:getWorldItem()
		local fresh = tostring(w:getHighlightColor(0)) .. tostring(w:isOutlineHighlight(0))
		w:setHighlighted(0, true, false)
		local on = { w:isHighlighted(0), tostring(w:getHighlightColor(0)), w:isOutlineHighlight(0), w:getOutlineHighlightCol(0), w:isOutlineHighlight(1), w:isHighlighted(1) }
		w:setHighlighted(0, false, false)
		return fresh, on[1], on[2], on[3], on[4], on[5], on[6], w:isHighlighted(0), w:isOutlineHighlight(0)",
	);
	assert_eq!(
		r,
		[
			"Color (0.9,1.0,0.0,1.0)false",
			"true",
			"Color (0.5,1.0,1.0,1.0)",
			"true",
			"-129",
			"false",
			"false",
			"false",
			"false"
		]
	);
}

#[test]
fn the_forms_without_a_player_leave_a_floor_items_colour_and_outline_alone() {
	let Some(engine) = started() else {
		return;
	};
	let r = run(
		&engine,
		"local item = sq:AddWorldInventoryItem('Base.Nails', 0.3, 0.3, 0)
		local w = item:getWorldItem()
		w:setHighlighted(true, false)
		return w:isHighlighted(), tostring(w:getHighlightColor(0)), w:isOutlineHighlight()",
	);
	assert_eq!(r, ["true", "Color (0.9,1.0,0.0,1.0)", "false"]);
}
