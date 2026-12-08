//! The animation plugin: the library and clip store resources and the systems of the Animation stage.

use pz_actors::{ActionEvents, ActorsPlugin, AttackReports, MeleeDelay, WindowFlips};
use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_player::{HandRequests, PlayerPlugin, StrafeByClips};
use pz_stages::{SimStage, WorldSeedNumber, insert_unless_present};

use crate::ecs::resources::animation_library::AnimationLibrary;
use crate::ecs::resources::clip_store::ClipStore;
use crate::ecs::resources::idle_blend_variant::IdleBlendVariant;
use crate::ecs::resources::window_events::WindowEvents;
use crate::ecs::systems::accept_attack_presses::accept_attack_presses;
use crate::ecs::systems::advance_tracks::advance_tracks;
use crate::ecs::systems::apply_falls::apply_falls;
use crate::ecs::systems::apply_traversal_events::apply_traversal_events;
use crate::ecs::systems::apply_traversal_states::apply_traversal_states;
use crate::ecs::systems::apply_wall_hits::apply_wall_hits;
use crate::ecs::systems::choose_nodes::choose_nodes;
use crate::ecs::systems::clear_attack_reports::clear_attack_reports;
use crate::ecs::systems::collect_action_events::collect_action_events;
use crate::ecs::systems::collect_window_events::collect_window_events;
use crate::ecs::systems::end_vaults::end_vaults;
use crate::ecs::systems::end_bite_reactions::end_bite_reactions;
use crate::ecs::systems::evaluate_action_states::evaluate_action_states;
use crate::ecs::systems::extract_root_motion::extract_root_motion;
use crate::ecs::systems::fall_melee_delay::fall_melee_delay;
use crate::ecs::systems::fire_node_events::fire_node_events;
use crate::ecs::systems::follow_action_variables::follow_action_variables;
use crate::ecs::systems::follow_death::follow_death;
use crate::ecs::systems::follow_encumbrance::follow_encumbrance;
use crate::ecs::systems::follow_held_hands::follow_held_hands;
use crate::ecs::systems::hold_body_without_nodes::hold_body_without_nodes;
use crate::ecs::systems::hold_flags_while_alive::hold_flags_while_alive;
use crate::ecs::systems::lie_the_dead::lie_the_dead;
use crate::ecs::systems::mix_drawn_poses::mix_drawn_poses;
use crate::ecs::systems::mix_poses::mix_poses;
use crate::ecs::systems::player_animation_variables::player_animation_variables;
use crate::ecs::systems::publish_attack_state::publish_attack_state;
use crate::ecs::systems::publish_clip_speed::publish_clip_speed;
use crate::ecs::systems::resolve_melee_swings::resolve_melee_swings;
use crate::ecs::systems::run_window_climbs::run_window_climbs;
use crate::ecs::systems::run_attack_events::run_attack_events;
use crate::ecs::systems::run_window_states::run_window_states;
use crate::ecs::systems::set_animator_layers::set_animator_layers;
use crate::ecs::systems::set_look_angle::set_look_angle;
use crate::ecs::systems::set_twist_switch::set_twist_switch;
use crate::ecs::systems::start_bite_reactions::start_bite_reactions;
use crate::ecs::systems::start_melee_swings::start_melee_swings;
use crate::ecs::systems::start_vaults::start_vaults;
use crate::ecs::systems::start_window_climbs::start_window_climbs;
use crate::ecs::systems::start_window_tasks::start_window_tasks;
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
		// The order of tied outline points of a blend field is drawn per node file, from the world seed's own stream, unless a setting pins it.
		insert_unless_present(ctx, IdleBlendVariant::Random);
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
		// An actor the host gave a drawn pose has it mixed once the simulated pose is (Q339); the simulated pose is the stock's either way.
		ctx.add_system(stage, mix_drawn_poses).after(mix_poses);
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
		// What a timed action's animation calls set reaches the animation variables before the machine runs (the actions sub-state, the node choice).
		ctx.add_system(stage, follow_action_variables).before(evaluate_action_states);
		// What the hands hold sets the stance variables and the arm masks before the machine runs.
		ctx.add_system(stage, follow_held_hands).before(evaluate_action_states);
		// The weight carried sets `isOverEncumbered`, which the entries from rest into the run and the sprint read.
		ctx.add_system(stage, follow_encumbrance).before(evaluate_action_states);
		ctx.add_system(stage, publish_clip_speed).after(extract_root_motion);
		// A traversal state sets its variables before the nodes of the update are chosen; the events of the nodes act after they fired.
		ctx.add_system(stage, apply_traversal_states)
			.after(evaluate_action_states)
			.before(set_animator_layers);
		ctx.add_system(stage, apply_traversal_events).after(fire_node_events);
		// A window the player was told to open or shut starts its state before the machine runs; the events of its nodes are acted on after they
		// fired, and the step ends the state, moves the sash and draws the struggle.
		insert_unless_present(ctx, HandRequests::default());
		insert_unless_present(ctx, WindowEvents::default());
		insert_unless_present(ctx, WindowFlips::default());
		// The events of the nodes are kept for the running timed action of the character: the hotbar actions end by them.
		insert_unless_present(ctx, ActionEvents::default());
		ctx.add_system(stage, collect_action_events).after(fire_node_events);
		ctx.add_system(stage, start_window_tasks).before(evaluate_action_states);
		ctx.add_system(stage, collect_window_events).after(fire_node_events);
		ctx.add_exclusive(stage, run_window_states).after(collect_window_events);
		// A window the player was told to climb through starts its climb state before the machine runs; the move through it follows the state.
		ctx.add_system(stage, start_window_climbs).before(evaluate_action_states);
		ctx.add_system(stage, run_window_climbs).after(apply_traversal_events);
		// A press of the attack button starts a melee swing before the machine runs; the events of the swing's nodes act after they fired.
		insert_unless_present(ctx, MeleeDelay::default());
		insert_unless_present(ctx, AttackReports::default());
		// The reports of the last update are cleared when the next update begins, so the reports of the Zombies stage (a hit applied, a zombie dead) are still
		// there for the Lua host in the Net stage that follows the Animation stage.
		ctx.add_system(SimStage::Clock, clear_attack_reports);
		ctx.add_system(stage, fall_melee_delay).before(accept_attack_presses);
		ctx.add_system(stage, accept_attack_presses).after(follow_held_hands);
		ctx.add_system(stage, start_melee_swings).before(evaluate_action_states);
		ctx.add_system(stage, run_attack_events).after(fire_node_events);
		ctx.add_system(stage, resolve_melee_swings).after(run_attack_events);
		// The attack flags the Lua reads follow the animation variables once the nodes' events acted.
		ctx.add_system(stage, publish_attack_state).after(run_attack_events);
		// A sprint into a wall is reported to the machine before it runs.
		ctx.add_system(stage, apply_wall_hits).before(evaluate_action_states);
		// A bite that landed on the player sets its reaction before the machine runs; the reaction ends with the machine's hit-reaction states.
		ctx.add_system(stage, start_bite_reactions).before(evaluate_action_states);
		ctx.add_system(stage, end_bite_reactions).after(evaluate_action_states);
		// A dead player's machine plays the fall and lies down by its data; lying on the floor is when its death call may run.
		ctx.add_system(stage, follow_death).before(evaluate_action_states);
		ctx.add_system(stage, lie_the_dead).after(evaluate_action_states);
		// A fall's reports set the variables before the machine chooses the state.
		ctx.add_system(stage, apply_falls).before(evaluate_action_states);
		// A vault the player starts is reported to the machine before it runs; the move by the vault ends with the climb state.
		ctx.add_system(stage, start_vaults).before(evaluate_action_states);
		ctx.add_system(stage, end_vaults).after(evaluate_action_states);
		// The spine twist of a person: its angles step after the nodes of the update are chosen (the maximum twist reads them), the switch
		// follows, and the pose of the update is mixed with both.
		ctx.add_system(stage, step_twist_angles).after(update_nodes).before(mix_poses);
		ctx.add_system(stage, set_twist_switch).after(step_twist_angles).before(mix_poses);
		// The cone's axis is this same body angle plus twist angle (vision V37 a), written once the twist has stepped.
		ctx.add_system(stage, set_look_angle).after(step_twist_angles);
		// An update in which nothing plays turns no body: taken back before the twist reads the body angle.
		ctx.add_system(stage, hold_body_without_nodes)
			.after(update_nodes)
			.before(step_twist_angles);
	}
}
