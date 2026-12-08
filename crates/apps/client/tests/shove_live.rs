//! The shove and the stomp in the played game (task WPN-10; spec sim/player-combat.md PA1, PA3, sim/weapon-melee.md WM3, WM16, WM19, sim/combat-hit.md H3, H5):
//! the shove key pushes a placed zombie back without hurting it and trains Strength, and at a crawler it is a stomp that hits it. The shipped Lua runs as shipped.

#[path = "common/melee_game.rs"]
mod melee_game;

use melee_game::{Game, SETUP, started_in_debug};

/// The events of the hit with the weapon each carried, and the experience of each skill.
const RECORDER: &str = r#"
PZR_EV = {}
local function add(text) PZR_EV[#PZR_EV + 1] = text end
Events.OnHitZombie.Add(function(z, a, part, w) add('OnHitZombie:' .. w:getType()) end)
Events.OnWeaponHitCharacter.Add(function(a, t, w, d) add('OnWeaponHitCharacter:' .. w:getType()) end)
Events.OnWeaponHitXp.Add(function(a, w, t, d, c) add('OnWeaponHitXp:' .. w:getType() .. ':' .. tostring(t:isOnFloor())) end)
Events.OnPlayerAttackFinished.Add(function(a, w) add('OnPlayerAttackFinished:' .. w:getType()) end)
function PZR_EV_TEXT() local s = table.concat(PZR_EV, ' ') PZR_EV = {} return s end
function PZR_STRENGTH() return p:getXp():getXP(Perks.Strength) end
"#;

fn started_with_recorder() -> Option<Game> {
	let mut game = started_in_debug()?;
	game.lua(SETUP);
	game.lua(RECORDER);
	game.ready_the_bat();
	Some(game)
}

fn events(game: &Game) -> Vec<String> {
	game.text("PZR_EV_TEXT()").split_whitespace().map(str::to_owned).collect()
}

fn strength(game: &Game) -> f64 {
	game.text("PZR_STRENGTH()").parse().expect("a number")
}

// ledger: sim.combat.shove.001, weapon.melee.events.001, weapon.melee.xp.002
// spec combat-hit H3, H5, weapon-melee WM16 (a), WM19: the shove key at a standing zombie in reach pushes it back (the stagger, a hit force below 1) and takes no
// health, adds no recent hit, fires the hit events with the bare hands and no experience event, and trains Strength by 2.
#[test]
fn the_shove_key_pushes_a_placed_zombie_back_without_hurting_it_and_trains_strength() {
	let Some(mut game) = started_with_recorder() else {
		return;
	};
	let zombie = game.place_zombie(0.7, "");
	let before = game.reaction(zombie);
	let east_before = game.east_of_player(zombie);
	let strength_before = strength(&game);
	let _ = events(&game);
	game.shove_key(true, 12);
	let after = game.reaction(zombie);
	let hit_events = events(&game);
	assert_eq!(after.health, before.health, "a shove takes no health: {before:?} then {after:?}");
	assert_eq!(after.recent_hits, 0, "{after:?}");
	assert!(
		matches!(after.state, pz_zombies::FightState::StaggeredBack { .. }),
		"the zombie is pushed into the stagger: {after:?}"
	);
	let force = after.hit_force.expect("a hit force");
	assert!(force > 0.0 && force <= 1.0, "the force of a hit whose damage is ignored is held to 1: {after:?}");
	assert!(
		game.east_of_player(zombie) > east_before,
		"the zombie was pushed away: {east_before} then {}",
		game.east_of_player(zombie)
	);
	// the shove ends 40 updates after the press: the finished event and the melee delay of 8
	game.frames_aiming(40, true, false);
	let seen: Vec<String> = hit_events.into_iter().chain(events(&game)).collect();
	assert!(seen.contains(&"OnHitZombie:BareHands".to_owned()), "{seen:?}");
	assert!(seen.contains(&"OnWeaponHitCharacter:BareHands".to_owned()), "{seen:?}");
	assert!(!seen.iter().any(|event| event.starts_with("OnWeaponHitXp")), "{seen:?}");
	assert!(seen.contains(&"OnPlayerAttackFinished:BareHands".to_owned()), "{seen:?}");
	assert!((strength(&game) - strength_before - 2.0).abs() < 1e-3);
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

// ledger: sim.combat.shove.001, weapon.melee.xp.001
// spec player-combat PA3 2, weapon-melee WM7 (e), WM16 (a): the shove key at a crawler within 0.6 tiles is a stomp that hits it for real (health falls, one recent
// hit) and fires the experience event with the bare hands at a character that is on the floor.
#[test]
fn the_shove_key_at_a_crawler_stomps_it_and_fires_the_experience_event_with_the_bare_hands() {
	let Some(mut game) = started_with_recorder() else {
		return;
	};
	let zombie = game.place_zombie(0.5, "crawler");
	let before = game.reaction(zombie);

	let _ = events(&game);
	// the collision moment is at 0.33 of a clip of 1.233 s played at 1.28 (about 19 updates after the press); the zombie takes the hit in the next update
	game.shove_key(true, 30);
	let after = game.reaction(zombie);
	let seen = events(&game);
	assert!(after.health < before.health, "the stomp took health: {before:?} then {after:?}: {seen:?}");
	assert_eq!(after.recent_hits, 1, "{after:?}");
	assert!(seen.contains(&"OnWeaponHitXp:BareHands:true".to_owned()), "{seen:?}");
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}
