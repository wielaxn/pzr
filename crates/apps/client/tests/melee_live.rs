//! The melee swing in the played game (task WPN-7; spec sim/player-combat.md PA1, PA2, PA25, PA26, sim/weapon-melee.md WM4, WM5, sim/weapon-equip.md WE13):
//! a press of the attack button while aiming starts the swing of the weapon in the hand, stops the queued timed actions, fires the Lua events of the
//! attack, and the melee delay that follows refuses the next press. The shipped Lua runs as shipped.

#[path = "common/melee_game.rs"]
mod melee_game;

use melee_game::{SETUP, started, started_in_debug};

// ledger: weapon.melee.state.001, weapon.equip.attackclearsqueue.001, weapon.melee.timing.001
#[test]
fn a_press_while_aiming_swings_the_bat_clears_the_queue_and_fires_the_attack_events() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(SETUP);
	game.ready_the_bat();
	game.lua("ISTimedActionQueue.add(ISEquipWeaponAction:new(p, PZR_HAMMER, 300, true, false))");
	game.frames_aiming(2, true, false);
	assert_eq!(
		game.text("p:getCharacterActions():size()"),
		"1",
		"the equip is running before the press"
	);
	let seen = game.swing();
	assert_eq!(seen.started, Some(0), "{seen:?}");
	assert_eq!(seen.weapon, "Base.BaseballBat", "{seen:?}");
	let product = seen.hit_point.expect("the swing's collision moment") as f32 * seen.combat_speed;
	assert!(
		(12.0..=18.0).contains(&product),
		"hit point x combat speed {product} (the stock's is 15.0 to 16.1): {seen:?}"
	);
	assert!(seen.finished.is_some_and(|at| at > seen.hit_point.unwrap_or(0)), "{seen:?}");
	assert_eq!(
		game.text("p:getCharacterActions():size()"),
		"0",
		"the press stopped the queued equip"
	);
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

// ledger: weapon.melee.delay.001
#[test]
fn a_press_during_the_melee_delay_is_refused_and_one_after_it_swings_again() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(SETUP);
	game.ready_the_bat();
	let first = game.swing();
	assert!(first.finished.is_some(), "{first:?}");
	game.lua("PZR_LOG = {}");
	game.frames_aiming(1, true, true);
	assert_eq!(game.text("PZR_LOG_TEXT()"), "", "a press during the delay starts no swing");
	// twelve units at 0.5 an update (the live clock is 0.8 of a unit's update): 24 updates in all
	game.frames_aiming(30, true, false);
	let second = game.swing();
	assert_eq!(second.started, Some(0), "{second:?}");
}

#[test]
fn a_press_without_the_aim_input_swings_nothing() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(SETUP);
	game.ready_the_bat();
	game.frames_aiming(5, false, false);
	game.lua("PZR_LOG = {}");
	game.frames_aiming(1, false, true);
	game.frames_aiming(30, false, false);
	assert_eq!(game.text("PZR_LOG_TEXT()"), "");
}

// ledger: weapon.melee.state.001, weapon.equip.leave.001
#[test]
fn a_press_with_a_broken_weapon_never_swings_it_and_the_weapon_leaves_the_hands() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(SETUP);
	game.lua(
		"PZR_HAMMER:setCondition(0) p:setPrimaryHandItem(PZR_HAMMER) p:setSecondaryHandItem(nil)",
	);
	game.frames(2);
	game.lua("PZR_LOG = {}");
	game.frames_aiming(1, true, true);
	game.frames_aiming(30, true, false);
	let events = game.text("PZR_LOG_TEXT()");
	assert!(!events.contains("Base.Hammer"), "the broken hammer is not swung: {events}");
	assert_eq!(game.text("tostring(p:getPrimaryHandItem())"), "nil", "the weapon left the hands");
	assert_eq!(
		game.text("p:getInventory():contains(PZR_HAMMER)"),
		"true",
		"and stays in the inventory"
	);
}

// ledger: sim.player.combat.hitmoment.001, weapon.melee.xp.001
#[test]
fn a_bat_swing_hits_a_placed_zombie_which_staggers_and_the_experience_event_fires() {
	let Some(mut game) = started_in_debug() else {
		return;
	};
	game.lua(SETUP);
	game.lua(
		"PZR_XP = {} Events.OnWeaponHitXp.Add(function(a, w, t, d, c) PZR_TARGET = t PZR_XP[#PZR_XP + 1] = w:getFullType() .. ' ' .. d .. ' ' .. c .. ' ' .. tostring(instanceof(t, 'IsoZombie')) .. ' ' .. tostring(a:getLastHitCount()) end)",
	);
	game.ready_the_bat();
	let zombie = game.place_zombie(1.0, "");
	let before = game.reaction(zombie);
	assert_eq!((before.recent_hits, before.state), (0, pz_zombies::FightState::Free), "{before:?}");
	let blunt_before: f64 = game.text("p:getXp():getXP(Perks.Blunt)").parse().expect("a number");
	let seen = game.swing();
	assert!(seen.hit_point.is_some(), "{seen:?}");
	game.frames_aiming(6, true, false);
	let after = game.reaction(zombie);
	assert!(after.health < before.health, "the hit took health: {before:?} then {after:?}");
	assert_eq!(after.recent_hits, 1, "{after:?}");
	assert!(
		matches!(
			after.state,
			pz_zombies::FightState::StaggeredBack { .. } | pz_zombies::FightState::Falling { .. }
		),
		"the zombie reacts to the hit: {after:?}"
	);
	assert!(after.hit_force.is_some_and(|force| force > 0.0), "{after:?}");
	let events = game.text("table.concat(PZR_XP, ';')");
	assert!(
		events.starts_with("Base.BaseballBat ")
			&& events.ends_with(" 1 true 1")
			&& !events.contains(';'),
		"OnWeaponHitXp fires once, with the bat, the damage applied, one character hit and a zombie: {events}"
	);
	// the engine's side of the experience: the global the shipped code awards through, the weapon's category and the zombie's kind
	game.lua("addXp(p, Perks.Blunt, 8)");
	let blunt_after: f64 = game.text("p:getXp():getXP(Perks.Blunt)").parse().expect("a number");
	assert!(
		blunt_after > blunt_before,
		"addXp gave Blunt experience: {blunt_before} then {blunt_after}"
	);
	assert_eq!(game.text("PZR_BAT:isOfWeaponCategory(WeaponCategory.BLUNT)"), "true");
	assert_eq!(game.text("PZR_BAT:isOfWeaponCategory(WeaponCategory.AXE)"), "false");
	assert_eq!(game.text("PZR_TARGET:isZombie()"), "true");
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
	let raised =
		game.menu.current_game().map(|game| game.lua_errors().to_vec()).unwrap_or_default();
	assert!(raised.is_empty(), "handlers raised: {raised:?}");
}
