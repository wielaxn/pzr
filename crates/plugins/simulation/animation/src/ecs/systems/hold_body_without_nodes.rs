//! Animation stage: an update in which no node of the player plays turns no body (locomotion matrix LM2, QUESTIONS
//! `anim.state.nonode.reset.001`).

use pz_actors::LocalPlayer;
use pz_entities::Query;
use pz_player::BodyTurn;

use crate::ecs::components::animator::Animator;

/// Takes back the body's turn step of this update when the animator ends it with layers and no live node in any of them: the player's
/// step ran before the animation, and the body of the stock does not move in an update with nothing to play (updates 236 of
/// `adspam_rest_sprint_e_p8` and 89 of `spam_sprint_10`: the body stands still, all 56 such updates of the stock's logs).
pub fn hold_body_without_nodes(mut players: Query<(&Animator, &mut BodyTurn, &LocalPlayer)>) {
	for (animator, body, _) in players.iter() {
		if plays_nothing(animator) {
			body.0.take_back_last_step();
		}
	}
}

/// The animator has a layer and no layer has a live node.
pub fn plays_nothing(animator: &Animator) -> bool {
	!animator.layers.is_empty() && animator.layers.iter().all(|layer| layer.nodes.is_empty())
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::types::Layer;

	#[test]
	fn an_animator_with_layers_and_no_node_plays_nothing() {
		let mut animator = Animator::default();
		assert!(
			!plays_nothing(&animator),
			"no layer at all is a player that has not been animated yet"
		);
		animator.layers.push(Layer::playing("idle"));
		assert!(plays_nothing(&animator));
	}
}
