//! Q339, a cosmetic fix: the drawn arms of a held aim stay in the aim pose through a tap of a movement key.
//!
//! A tap hands the nodes of the root layer and of the aim's sub-layer over each time, and the new nodes rise from nothing, so for a few updates
//! the tracks leave most of an arm bone's weight unspent and the mix takes it from the pose of the update before (animation-clips AC12). The
//! drawn arms then drift into whatever the strafing clip holds. Here the drawn mix gives each current aim node one more track at full weight
//! on the bones the aim owns, so the arms and the spine take the aim pose of the update, and nothing else about the mix changes. The
//! simulated pose, the node weights and the root motion are the stock's.

use pz_skeleton::{LAYER_COUNT, Skeleton};

use crate::ecs::resources::clip_store::ClipStore;
use crate::ecs::resources::kind_animation::KindAnimation;
use crate::logic::pose_mixing::{Sampled, bone_weight_array, node_track_pose};
use crate::types::{Layer, LiveNode};

/// The states that play the aim pose: `aim`, `aim-strafe` and `aim-sneak` (the names of the animation sets and action groups of the player).
const AIM_STATE_PREFIX: &str = "aim";

/// The held tracks sit above every real layer, so they spend each bone's budget first.
const HOLD_LAYER: u8 = LAYER_COUNT - 1;

/// A node at this weight is fully in; the aim pose it plays needs no help.
const FULL_WEIGHT: f32 = 1.0;

/// A node of an aim state that the layer still chooses: not handed over to another state, not fading out, not waiting for a transition clip.
fn is_current_aim_node(live: &LiveNode) -> bool {
	live.state.starts_with(AIM_STATE_PREFIX) && !live.handed_over && !live.leaving && !live.held
}

fn current_aim_nodes(layers: &[Layer]) -> impl Iterator<Item = &LiveNode> {
	layers.iter().flat_map(|layer| layer.nodes.iter()).filter(|live| is_current_aim_node(live))
}

/// Whether the arms count as settled in the aim pose after this update: the aim is held, an aim node is in play, and the aim pose has been at
/// full weight since the aim began (`was_settled`), so the arms are known to be where the pose puts them. An aim that is still rising from
/// another pose (the aim pressed while walking) is not settled: its arms blend in as the stock's do.
pub fn aim_arms_settled(
	was_settled: bool,
	aiming: bool,
	layers: &[Layer],
) -> bool {
	if !aiming {
		return false;
	}
	let mut aim_nodes = current_aim_nodes(layers).peekable();
	aim_nodes.peek().is_some()
		&& (was_settled || aim_nodes.any(|live| live.weight() >= FULL_WEIGHT))
}

/// The tracks that hold the aim pose: for each current aim node that is not yet at full weight, its tracks again at full weight on the bones
/// that node plays on (its own list, or the default list, as a sub-layer node's), in the layer above all others.
pub(crate) fn aim_hold_tracks<'a>(
	layers: &'a [Layer],
	kind: &KindAnimation,
	clips: &ClipStore,
	skeleton: &Skeleton,
) -> Vec<Sampled<'a>> {
	let mut held = Vec::new();
	for live in current_aim_nodes(layers).filter(|live| live.weight() < FULL_WEIGHT) {
		let Some(node) = kind.node(&live.state, live.node) else {
			continue;
		};
		let bone_weights = bone_weight_array(node, skeleton);
		for track in live.tracks.iter().filter(|track| track.share > 0.0) {
			let Some(pose) = node_track_pose(clips, skeleton, node, track) else {
				continue;
			};
			held.push(Sampled {
				clip: &track.clip,
				time: track.time,
				layer: HOLD_LAYER,
				priority: node.priority,
				weight: track.share,
				finished: track.finished,
				bone_weights: Some(bone_weights.clone()),
				pose,
			});
		}
	}
	held
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::types::LiveTrack;

	fn node(
		state: &str,
		progress: f32,
	) -> LiveNode {
		LiveNode {
			id: 0,
			state: state.to_owned(),
			node: 0,
			name: "aim_1handed".to_owned(),
			leaving: false,
			handed_over: false,
			held: false,
			progress,
			entry_in: None,
			entry_out: None,
			speed: 1.0,
			fresh: false,
			tracks: vec![LiveTrack {
				clip: "Bob_IdleAim1Hand".to_owned(),
				entry: None,
				primary: true,
				time: 0.0,
				share: 1.0,
				finished: false,
			}],
		}
	}

	fn layer_of(nodes: Vec<LiveNode>) -> Layer {
		Layer {
			nodes,
			..Layer::default()
		}
	}

	#[test]
	fn a_rising_aim_is_not_settled_until_it_is_at_full_weight() {
		let rising = [layer_of(vec![node("aim", 0.5)])];
		assert!(!aim_arms_settled(false, true, &rising));
		let full = [layer_of(vec![node("aim", 1.0)])];
		assert!(aim_arms_settled(false, true, &full));
	}

	#[test]
	fn a_settled_aim_stays_settled_while_its_nodes_are_handed_over_and_the_new_one_rises() {
		let mut old = node("aim", 0.7);
		old.handed_over = true;
		let tap = [layer_of(vec![old, node("aim-strafe", 0.05)])];
		assert!(aim_arms_settled(true, true, &tap));
		assert!(!aim_arms_settled(false, true, &tap));
	}

	#[test]
	fn the_aim_is_not_settled_without_the_aim_input_or_without_an_aim_node() {
		let full = [layer_of(vec![node("aim", 1.0)])];
		assert!(!aim_arms_settled(true, false, &full));
		let other = [layer_of(vec![node("strafe", 1.0)])];
		assert!(!aim_arms_settled(true, true, &other));
		let mut leaving = node("aim", 1.0);
		leaving.leaving = true;
		assert!(!aim_arms_settled(true, true, &[layer_of(vec![leaving])]));
	}
}
