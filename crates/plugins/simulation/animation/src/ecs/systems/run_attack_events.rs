//! Animation stage, after the nodes' events fired: the events of the attack nodes act on the player (spec animation-state AS22, weapon-melee WM2,
//! WM3, WM5, player-combat PA16, PA25). The report of the collision moment is made by `resolve_melee_swings`, which knows the hit list.

use pz_actors::{AttackReport, AttackReports, LocalPlayer, MeleeDelay};
use pz_entities::{In, Out, Query, ResMut};

use crate::ecs::components::action_machine::ActionMachine;
use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::handoffs::{FiredEvents, SwingMoments};
use crate::logic::melee_press::{
	ATTACK_ANIM, ATTACK_COLLISION_CHECKED, DO_SHOVE, INITIATE_ATTACK, PISTOL_WHIP_ANIM, SHOVE_ANIM,
	STOMP_ANIM, attack_variables_are_set, clear_attack_variables, in_an_attack_state,
};
use crate::logic::node_events::variable_assignment;
use crate::types::AnimationEvent;

/// The swing's hit moment: the engine decides who is hit.
const ATTACK_COLLISION_CHECK: &str = "AttackCollisionCheck";
/// The wait before the next swing, set at the end of the swing's node.
const SET_MELEE_DELAY: &str = "SetMeleeDelay";
/// The events whose parameter `TRUE` or `FALSE` sets the flag of the same name: the attack, the shove, the stomp and the pistol whip.
const FLAG_EVENTS: [&str; 4] = [ATTACK_ANIM, SHOVE_ANIM, STOMP_ANIM, PISTOL_WHIP_ANIM];

/// For each event of the local player's attack nodes, in the order they fired: the flag events set their variable (the end of `AttackAnim` ends the
/// attack and reports the finish; the rest of the attack's variables are cleared once the machine has left the attack state), `SetMeleeDelay` sets the delay, and the collision check is reported for the Lua host. The other attack events
/// (`BlockMovement`, `BlockTurn`, the sounds) are announced by the nodes and nothing here acts on them.
pub fn run_attack_events(
	fired: In<FiredEvents>,
	mut delay: ResMut<MeleeDelay>,
	mut reports: ResMut<AttackReports>,
	mut moments: Out<SwingMoments>,
	mut players: Query<(&mut AnimationVariables, &ActionMachine, &LocalPlayer)>,
) {
	for (variables, machine, _) in players.iter() {
		if attack_variables_are_set(variables)
			&& !variables.flag(INITIATE_ATTACK)
			&& !variables.flag(ATTACK_ANIM)
			&& !in_an_attack_state(&machine.0.current, &machine.0.children)
		{
			clear_attack_variables(variables);
		}
	}
	for event in &fired.0 {
		let mut view = players.view();
		let Some((variables, _, _)) = view.get_mut(event.actor) else {
			continue;
		};
		match event.name.as_str() {
			ATTACK_COLLISION_CHECK if !variables.flag(ATTACK_COLLISION_CHECKED) => {
				variables.set_flag(ATTACK_COLLISION_CHECKED, true);
				moments.0.push(event.actor);
			}
			SET_MELEE_DELAY => {
				if let Ok(value) = event.parameter.trim().parse::<f32>() {
					delay.0 = value;
				}
				if shove_or_stomp_ends(variables) {
					variables.set_flag(INITIATE_ATTACK, false);
					reports.0.push(AttackReport::Finished {
						player: event.actor,
						bare_hands: true,
					});
				}
			}
			name if FLAG_EVENTS.contains(&name) => {
				if set_flag_event(variables, event) {
					reports.0.push(AttackReport::Finished {
						player: event.actor,
						bare_hands: variables.flag(DO_SHOVE),
					});
				}
			}
			_ => {}
		}
	}
}

/// A shove or a stomp ends where its node sets the delay: the nodes hold their flag by `FlagWhileAlive` or end it with an event of their own, and the
/// attack is over once the delay is set, so `initiateAttack` falls and the machine does not take the shove again.
fn shove_or_stomp_ends(variables: &AnimationVariables) -> bool {
	variables.flag(DO_SHOVE) && variables.flag(INITIATE_ATTACK)
}

/// The flag of the event's name takes the parameter `TRUE` or `FALSE`; a parameter of the form `name=value` assigns that variable instead. The end of the
/// attack animation ends the attack: `initiateAttack` falls, and the answer is true so that the finish is reported.
fn set_flag_event(
	variables: &mut AnimationVariables,
	event: &AnimationEvent,
) -> bool {
	if let Some((name, value)) = variable_assignment(&event.parameter) {
		variables.set(&name, value);
		return false;
	}
	let on = event.parameter.trim().eq_ignore_ascii_case("true");
	variables.set_flag(&event.name, on);
	let attack_ended = event.name == ATTACK_ANIM && !on;
	if attack_ended {
		variables.set_flag(INITIATE_ATTACK, false);
	}
	attack_ended
}
