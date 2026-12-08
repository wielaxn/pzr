//! Animation stage, before the machine runs: the attack button while the player's aim state is on, or a press of the shove key, is accepted or refused
//! (spec player-combat PA1, PA2, PA26; weapon-melee WM4, PB1).

use pz_actors::logic::held_hands::HandsHeld;
use pz_actors::{Inventory, LocalPlayer, MeleeDelay};
use pz_entities::hecs::Entity;
use pz_entities::{Out, Query, Res, ResMut};
use pz_items::inventory::ItemStore;
use pz_player::{Aiming, HandRequest, HandRequests, PlayerKeys};

use crate::ecs::components::action_machine::ActionMachine;
use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::handoffs::{AcceptedPress, AttackPresses, PressedKey};
use crate::logic::melee_press::{ATTACK_ANIM, INITIATE_ATTACK, state_takes_a_press};

type PlayerParts<'a> =
	(Entity, &'a Aiming, &'a Inventory, &'a ActionMachine, &'a AnimationVariables, &'a LocalPlayer);

/// Takes the attack button and the shove key of this update. The attack button is read as a state (PB1): while it is down and the player's aim state
/// is on, a swing is accepted when no attack is under way, the melee delay has run out and the machine is in a state that has a way into the swing, so a
/// button held down swings again when the delay has run out, and a click let go before the aim state is on starts nothing. A swing with a weapon at
/// condition 0 in the primary hand is refused and the weapon is asked to leave the hands (WM4). The shove key is a press: it needs no aim and no ready
/// weapon, and takes the update from the attack button (PA1). The accepted presses go to `start_melee_swings`.
pub fn accept_attack_presses(
	items: Option<Res<ItemStore>>,
	mut keys: ResMut<PlayerKeys>,
	delay: Res<MeleeDelay>,
	mut hand_requests: ResMut<HandRequests>,
	mut accepted: Out<AttackPresses>,
	mut players: Query<PlayerParts<'_>>,
) {
	let attack_held = keys.attack_held;
	let shoves = std::mem::take(&mut keys.shove_presses);
	let Some(items) = items else {
		return;
	};
	if (!attack_held && shoves == 0) || delay.blocks_a_press() {
		return;
	}
	for (player, aiming, inventory, machine, variables, _) in players.iter() {
		if !state_takes_a_press(&machine.0.current) || attack_under_way(variables) {
			continue;
		}
		if shoves > 0 {
			accepted.0.push(AcceptedPress {
				player,
				key: PressedKey::Shove,
			});
			continue;
		}
		if !attack_held || !aiming.0 {
			continue;
		}
		if holds_broken_weapon(&items, HandsHeld::of_inventory(&items, inventory.container)) {
			hand_requests.0.push(HandRequest::ReleaseBrokenWeapon {
				player,
			});
			continue;
		}
		accepted.0.push(AcceptedPress {
			player,
			key: PressedKey::Attack,
		});
	}
}

/// No press is accepted while an attack is under way: `initiateAttack` waits for the machine, `AttackAnim` plays.
fn attack_under_way(variables: &AnimationVariables) -> bool {
	variables.flag(INITIATE_ATTACK) || variables.flag(ATTACK_ANIM)
}

/// Whether the primary hand holds a weapon at condition 0 (WM4: the press is refused and the weapon leaves the hands).
fn holds_broken_weapon(
	items: &ItemStore,
	hands: HandsHeld,
) -> bool {
	hands.primary.is_some_and(|held| {
		let item = items.item(held);
		item.weapon().is_some() && item.condition().is_broken()
	})
}
