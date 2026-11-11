//! The shipped make-up apply action run in our Lua runtime on a headless player (spec render.models.materials.001 MM20 (b), MM27). The VM is the client
//! boot's: the shipped shared Lua with the character, item and body-location classes over a small simulated world. Needs the install named in
//! `.local/config.toml` and the API list (`.local/lua-api/surface.txt`); without them the tests say so and pass.

use pz_lua::Value;
use pz_lua_api::{ClientStart, DEFAULT_SURFACE_LIST, LuaHost};
use pz_probe_kit::config::{oracle_install, repo_root};

const MAKE_UP_LOCATIONS: [&str; 4] =
	["base:makeup_fullface", "base:makeup_eyes", "base:makeup_eyesshadow", "base:makeup_lips"];
const LIPSTICK_USES: f64 = 5.0;

fn booted() -> Option<LuaHost> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	if !repo_root().join(DEFAULT_SURFACE_LIST).is_file() {
		eprintln!("skipped: no API list at {DEFAULT_SURFACE_LIST} (tools/gen_lua_api)");
		return None;
	}
	Some(LuaHost::boot_client(&install, None, &ClientStart::default()).expect("the client boots"))
}

fn run(
	host: &LuaHost,
	chunk: &str,
) -> Vec<Value> {
	host.lua().eval(chunk, "=make_up_action").unwrap_or_else(|why| panic!("{chunk}: {why}"))
}

/// A player in a simulated world with a lipstick in the inventory, as globals of the VM.
const PLAYER_WITH_LIPSTICK: &str = "
	local desc = SurvivorFactory.CreateSurvivor()
	player = IsoPlayer.new(getCell(), desc, 10, 10, 0)
	lipstick = player:getInventory():AddItem('Base.Lipstick')
	return lipstick:getCurrentUses()";

#[test]
fn every_make_up_of_the_table_makes_an_item_at_one_of_the_four_locations() {
	let Some(host) = booted() else {
		return;
	};
	let definitions = host.make_up_definitions();
	assert_eq!(definitions.len(), 27);
	for definition in &definitions {
		let chunk = format!(
			"local item = instanceItem('{}'); return tostring(item:getBodyLocation())",
			definition.item
		);
		let location = run(&host, &chunk)[0].as_text().expect("a location");
		assert!(MAKE_UP_LOCATIONS.contains(&location.as_str()), "{}: {location}", definition.name);
	}
}

#[test]
fn a_new_player_holds_a_lipstick_with_five_uses() {
	let Some(host) = booted() else {
		return;
	};
	assert_eq!(run(&host, PLAYER_WITH_LIPSTICK)[0].as_number(), Some(LIPSTICK_USES));
}

/// What `ISApplyMakeUp:complete()` must do on the player: wear the item at its location, spend one use, answer true. Blocked, in the names of the Lua
/// API list that are placeholders today: `DrainableComboItem.getMakeUpType` (answers nil, so the action ends false at its first check), `InventoryItem.getType` (answers nil),
/// `IsoPlayer.getWornItem` (the item worn at a location: nothing can read what was set), `IsoPlayer.removeWornItem` (taking the previous make-up off;
/// the washing action's four), and the multiplayer sends `sendAddItemToContainer`, `sendClothing`, `sendItemStats` (no-ops in single player). With
/// `getMakeUpType` answering `Lips` the action returned true and the lipstick went from 5 uses to 4, so the rest of the route works.
#[test]
#[ignore = "blocked: getMakeUpType, InventoryItem.getType, IsoPlayer.getWornItem and removeWornItem are placeholders of the Lua API list (lua_classes)"]
fn the_shipped_apply_action_puts_the_make_up_on_the_player_and_spends_one_use() {
	let Some(host) = booted() else {
		return;
	};
	run(&host, PLAYER_WITH_LIPSTICK);
	let answer = run(
		&host,
		"
		local action = ISApplyMakeUp:new(player, lipstick, 'Base.MakeUp_LipsRed')
		local done = action:complete()
		local worn = player:getWornItem(ItemBodyLocation.MAKE_UP_LIPS)
		return done, lipstick:getCurrentUses(), worn and worn:getType()",
	);
	assert_eq!(answer[0].as_bool(), Some(true));
	assert_eq!(answer[1].as_number(), Some(LIPSTICK_USES - 1.0));
	assert_eq!(answer[2].as_text().as_deref(), Some("MakeUp_LipsRed"));
	// a second make-up at the same location replaces the first
	let second = run(
		&host,
		"
		ISApplyMakeUp:new(player, lipstick, 'Base.MakeUp_LipsBlue'):complete()
		return player:getWornItem(ItemBodyLocation.MAKE_UP_LIPS):getType()",
	);
	assert_eq!(second[0].as_text().as_deref(), Some("MakeUp_LipsBlue"));
}
