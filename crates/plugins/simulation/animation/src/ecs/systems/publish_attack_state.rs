//! Animation stage, after the nodes' events acted: the attack flags of the player's animation variables become the character's state the Lua reads
//! (`isInitiateAttack`, `isAttackStarted`, `isPerformingAttackAnimation`, `isDoShove`, `isDoStomp`) and the player plugin's aim reads (an attack
//! in progress aims: player-aiming AIM-A5).

use pz_actors::{CharacterState, LocalPlayer};
use pz_entities::Query;

use crate::ecs::components::animation_variables::AnimationVariables;
use crate::logic::melee_press::{
	ATTACK_ANIM, DO_SHOVE, DO_STOMP, INITIATE_ATTACK, PISTOL_WHIP_ANIM, SHOVE_ANIM, STOMP_ANIM,
};

/// The variables of the animations that count as an attack in progress.
const HOSTILE_ANIMATIONS: [&str; 4] = [ATTACK_ANIM, SHOVE_ANIM, STOMP_ANIM, PISTOL_WHIP_ANIM];

/// Copies the attack flags into the [`CharacterState`] of each local player that has one.
pub fn publish_attack_state(mut players: Query<(&AnimationVariables, &mut CharacterState, &LocalPlayer)>) {
	for (variables, state, _) in players.iter() {
		state.initiate_attack = variables.flag(INITIATE_ATTACK);
		state.attack_started = variables.flag(ATTACK_ANIM);
		state.performing_hostile_animation = HOSTILE_ANIMATIONS.iter().any(|name| variables.flag(name));
		state.do_shove = variables.flag(DO_SHOVE);
		state.do_stomp = variables.flag(DO_STOMP);
	}
}
