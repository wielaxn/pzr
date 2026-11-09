//! The animation plugin: the library and clip store resources and the systems of the Animation stage.

use pz_actors::ActorsPlugin;
use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_player::{PlayerPlugin, StrafeByClips};
use pz_stages::{SimStage, WorldSeedNumber, insert_unless_present};

use crate::ecs::resources::animation_library::AnimationLibrary;
use crate::ecs::resources::clip_store::ClipStore;
use crate::ecs::systems::advance_tracks::advance_tracks;
use crate::ecs::systems::choose_nodes::choose_nodes;
use crate::ecs::systems::evaluate_action_states::evaluate_action_states;
use crate::ecs::systems::extract_root_motion::extract_root_motion;
use crate::ecs::systems::fire_node_events::fire_node_events;
use crate::ecs::systems::hold_flags_while_alive::hold_flags_while_alive;
use crate::ecs::systems::mix_poses::mix_poses;
use crate::ecs::systems::player_animation_variables::player_animation_variables;
use crate::ecs::systems::publish_clip_speed::publish_clip_speed;
use crate::ecs::systems::set_animator_layers::set_animator_layers;
use crate::ecs::systems::set_twist_switch::set_twist_switch;
use crate::ecs::systems::step_twist_angles::step_twist_angles;
use crate::ecs::systems::update_nodes::update_nodes;

/// The generic animation of actors of any kind: the action state machine, the animator, root motion, events and the pose, for every
/// actor that carries the animation components (`animation_bundle`). The host supplies the `AnimationLibrary` and the `ClipStore`
/// (`load_animation_library`, `load_clip_store`); without them no actor is animated and the plugin does nothing. It knows no kind: the
/// variables of an actor are set by a system of the kind's own, before `evaluate_action_states`.
pub struct ActorAnimationPlugin;

impl Plugin for ActorAnimationPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		insert_unless_present(ctx, AnimationLibrary::default());
		insert_unless_present(ctx, ClipStore::default());
		// The speed multipliers of nodes draw from the world seed, like every stage's random streams.
		insert_unless_present(ctx, WorldSeedNumber(0));
		let stage = SimStage::Animation;
		ctx.add_system(stage, evaluate_action_states);
		ctx.add_system(stage, set_animator_layers).after(evaluate_action_states);
		ctx.add_system(stage, choose_nodes).after(set_animator_layers);
		ctx.add_system(stage, update_nodes).after(choose_nodes);
		ctx.add_system(stage, advance_tracks).after(update_nodes);
		ctx.add_system(stage, fire_node_events).after(advance_tracks);
		ctx.add_system(stage, hold_flags_while_alive).after(fire_node_events);
		ctx.add_system(stage, extract_root_motion).after(advance_tracks);
		ctx.add_system(stage, mix_poses).after(advance_tracks);
	}
}

/// The animation of the local player: the generic animation plus the system that turns the player's locomotion into animation variables
/// and the one that hands the clips' speed to the player's step (which reads it only when `PlayerSpeedSource` is `ClipTravel`).
pub struct AnimationPlugin;

impl Plugin for AnimationPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![ActorsPlugin, PlayerPlugin, ActorAnimationPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		// The strafe clips' travel moves an aiming player: their sum is the stock's step (`tests/aim_stock_motion.rs`).
		insert_unless_present(ctx, StrafeByClips::default());
		if let Some(mut by_clips) = ctx.resources.write::<StrafeByClips>() {
			by_clips.0 = true;
		}
		let stage = SimStage::Animation;
		ctx.add_system(stage, player_animation_variables).before(evaluate_action_states);
		ctx.add_system(stage, publish_clip_speed).after(extract_root_motion);
		// The spine twist of a person: its angles step after the nodes of the update are chosen (the maximum twist reads them), the switch
		// follows, and the pose of the update is mixed with both.
		ctx.add_system(stage, step_twist_angles).after(update_nodes).before(mix_poses);
		ctx.add_system(stage, set_twist_switch).after(step_twist_angles).before(mix_poses);
	}
}
