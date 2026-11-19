//! The slots probe (`tests/oracle/items/s1_equip_wear.lua`) on our engine: the rows that the spec writes down as measured (spec/sim/inventory-engine.md
//! CE1 to CE5, EV1, EV4) come out as written. The stock's own rows are compared by `python3 tests/oracle/items/check_s1.py --ours OUT`; this test
//! needs only the install and the prepared surface list, and does nothing without them.

use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::{ProbeFiles, ProbeHost, SurfaceList};
use serde_json::Value as Json;

const SURFACE_LIST: &str = ".local/lua-api/surface.txt";
const PROBE_FILE: &str = "s1_equip_wear.lua";

/// The lines of the slots probe, parsed; none when the install or the surface list is missing.
fn run_probe() -> Option<Vec<Json>> {
	let install = oracle_install().ok().filter(|path| path.join("media/lua/shared").is_dir())?;
	let list = repo_root().join(SURFACE_LIST);
	let surface = SurfaceList::read_file_or_empty(&list).ok().filter(|s| !s.classes.is_empty())?;
	let files = ProbeFiles::read_named(&ProbeFiles::folder_of(&repo_root()), &[PROBE_FILE])
		.expect("the probe file reads");
	let host = ProbeHost::boot(&install, &surface).expect("the probe host boots");
	let run = host.run(&files.driver_source, &files.joined_source).expect("the probe runs");
	Some(run.lines.iter().map(|line| serde_json::from_str(line).expect("a JSON line")).collect())
}

fn row<'a>(
	lines: &'a [Json],
	tag: &str,
) -> &'a Json {
	lines.iter().find(|line| line["tag"] == tag).unwrap_or_else(|| panic!("no row {tag}"))
}

/// The events of a row with the player's name left out: `OnEquipPrimary(Base.Axe)`.
fn events(
	lines: &[Json],
	tag: &str,
) -> String {
	let text = row(lines, tag)["events"].as_str().unwrap_or_default().to_owned();
	without_player_text(&text)
}

/// Drops the text of the player object from an event log: it prints with an id that differs from run to run.
fn without_player_text(text: &str) -> String {
	let mut out = String::new();
	let mut rest = text;
	while let Some(start) = rest.find("IsoPlayer{") {
		out.push_str(&rest[..start]);
		out.push_str("player");
		let end = rest[start..].find('}').map_or(rest.len(), |at| start + at + 1);
		rest = &rest[end..];
	}
	out.push_str(rest);
	out
}

// ledger: sim.inventory.hands.001, sim.inventory.events.001
#[test]
fn a_hand_event_fires_once_per_change_with_the_new_item() {
	let Some(lines) = run_probe() else {
		return;
	};
	assert_eq!(events(&lines, "hand.set_primary"), "OnEquipPrimary(player,Base.BaseballBat)");
	assert_eq!(
		events(&lines, "hand.set_secondary_other"),
		"OnEquipSecondary(player,Base.KitchenKnife)"
	);
	assert_eq!(
		events(&lines, "hand.swap_primary_to_knife"),
		"OnEquipPrimary(player,Base.KitchenKnife)"
	);
	assert_eq!(
		row(&lines, "hand.swap_primary_to_knife")["v"],
		"bat_parent=nil knife_parent=t secondary=Base.KitchenKnife"
	);
}

#[test]
fn removing_from_the_hands_clears_each_hand_and_says_true_even_when_nothing_is_held() {
	let Some(lines) = run_probe() else {
		return;
	};
	assert_eq!(
		events(&lines, "hand.remove_from_hands"),
		"OnEquipPrimary(player) | OnEquipSecondary(player)"
	);
	assert_eq!(
		row(&lines, "hand.remove_from_hands")["v"],
		"ret=true primary=nil secondary=nil parent=nil"
	);
	assert_eq!(row(&lines, "hand.remove_from_hands_notheld")["v"], "ret=true");
	assert_eq!(events(&lines, "hand.remove_from_hands_notheld"), "");
	assert_eq!(row(&lines, "hand.is_equipped_after_clear")["v"], "ff");
}

#[test]
fn the_worn_list_is_in_layering_order_and_a_location_is_an_object() {
	let Some(lines) = run_probe() else {
		return;
	};
	assert_eq!(
		row(&lines, "worn.wear_hat")["v"],
		"base:hat=Base.Hat_Fedora,base:tshirt=Base.Tshirt_DefaultTEXTURE_TINT,base:shoes=Base.Shoes_Black"
	);
	assert_eq!(
		row(&lines, "worn.wear_by_constant")["v"],
		"base:hat=Base.Hat_Fedora,base:shoes=Base.Shoes_Black same=t"
	);
	assert_eq!(row(&lines, "worn.getbodylocationgroup")["v"], "true");
	assert_eq!(row(&lines, "worn.remove_hat_again")["ok"], "t");
}

#[test]
fn a_replaced_item_without_room_lies_on_the_floor() {
	let Some(lines) = run_probe() else {
		return;
	};
	assert_eq!(
		row(&lines, "worn.replace_when_full")["v"],
		"base:shoes=Base.Shoes_ArmyBoots shoes_in_inv=f floor=1"
	);
}

#[test]
fn attached_items_stay_in_the_inventory_and_weigh_seven_tenths() {
	let Some(lines) = run_probe() else {
		return;
	};
	assert_eq!(row(&lines, "attach.fresh")["v"], "size=0");
	assert_eq!(
		row(&lines, "attach.set")["v"],
		"get=Base.Axe size=1 slot=1 type=Back model=axe_back inInv=t"
	);
	assert_eq!(row(&lines, "attach.remove")["v"], "get=nil slot=1");
	assert_eq!(row(&lines, "attach.unknown_location")["v"], "get=nil size=0");
	let weight = row(&lines, "attach.weight")["v"].as_str().unwrap_or_default().to_owned();
	assert!(weight.starts_with("2.09999990") && weight.ends_with("vs 3"), "{weight}");
}

#[test]
fn the_drops_fire_the_hand_event_then_the_container_update_then_the_fall() {
	let Some(lines) = run_probe() else {
		return;
	};
	assert_eq!(
		events(&lines, "drop.heavy"),
		"OnEquipPrimary(player) | OnContainerUpdate() | onItemFall(Base.Bag_ALICEpack)"
	);
	assert_eq!(row(&lines, "drop.heavy")["v"], " -> Base.Bag_ALICEpack hand=nil inInv=f");
	assert_eq!(
		row(&lines, "drop.primary")["v"],
		"Base.Bag_ALICEpack -> Base.Bag_ALICEpack,Base.BaseballBat hand=nil"
	);
}

/// Runs a script of the test's own under the probe driver and parses its lines; none without the install.
fn run_script(script: &str) -> Option<Vec<Json>> {
	let install = oracle_install().ok().filter(|path| path.join("media/lua/shared").is_dir())?;
	let list = repo_root().join(SURFACE_LIST);
	let surface = SurfaceList::read_file_or_empty(&list).ok().filter(|s| !s.classes.is_empty())?;
	let files = ProbeFiles::read_named(&ProbeFiles::folder_of(&repo_root()), &[PROBE_FILE])
		.expect("the probe file reads");
	let host = ProbeHost::boot(&install, &surface).expect("the probe host boots");
	let run = host.run(&files.driver_source, script).expect("the script runs");
	Some(run.lines.iter().map(|line| serde_json::from_str(line).expect("a JSON line")).collect())
}

#[test]
fn removing_a_held_item_from_the_inventory_fires_the_hand_event_with_nothing() {
	let script = r#"
		local ctx = ...
		local bot = ctx.player()
		local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + 3, bot:getY(), 0)
		local seen = {}
		Events.OnEquipPrimary.Add(function(player, item) seen[#seen + 1] = item == nil and "nil" or item:getFullType() end)
		local bat = instanceItem("Base.BaseballBat")
		p:getInventory():AddItem(bat)
		p:setPrimaryHandItem(bat)
		p:getInventory():Remove(bat)
		ctx.emit({tag = "t", seen = table.concat(seen, ","), hand = tostring(p:getPrimaryHandItem())})
	"#;
	let Some(lines) = run_script(script) else {
		return;
	};
	assert_eq!(row(&lines, "t")["seen"], "Base.BaseballBat,nil");
	assert_eq!(row(&lines, "t")["hand"], "nil");
}

#[test]
fn wearing_over_an_excluded_location_takes_the_other_item_off() {
	let script = r#"
		local ctx = ...
		local bot = ctx.player()
		local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + 3, bot:getY(), 0)
		local hat, jacket = instanceItem("Base.Hat_Fedora"), instanceItem("Base.Jacket_Padded")
		p:getInventory():AddItem(hat) p:getInventory():AddItem(jacket)
		p:setWornItem(hat:getBodyLocation(), hat)
		p:setWornItem(jacket:getBodyLocation(), jacket)
		ctx.emit({tag = "t", n = p:getWornItems():size(), first = p:getWornItems():get(0):getItem():getFullType(), hat_worn = tostring(hat:isWorn()), in_inv = tostring(p:getInventory():contains(hat))})
	"#;
	let Some(lines) = run_script(script) else {
		return;
	};
	let worn = row(&lines, "t");
	assert_eq!(
		(worn["n"].as_i64(), worn["hat_worn"].as_str(), worn["in_inv"].as_str()),
		(Some(1), Some("false"), Some("true"))
	);
}
