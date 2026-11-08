//! Mods that must not make a plan, one for each way a replacement or an ordering can be wrong. Each is meant to be added to the
//! simulation's app and to be refused by `App::finish` with one `PlanError`.

use pz_entities::{In, Out, Plugin, PluginCtx};
use pz_stages::SimStage;
use pz_zombies::ecs::handoffs::{HearingResponses, SightNotices, Sounds};
use pz_zombies::ecs::systems::apply_goal_changes::apply_goal_changes;
use pz_zombies::ecs::systems::choose_actions::choose_actions;
use pz_zombies::ecs::systems::perceive_hearing::perceive_hearing;

use crate::reaction_tally::{ReactionTally, tally_reactions};

/// Orders the tally after the system that chooses the zombies' actions and before the one that applies their goals, which the vanilla
/// order has the other way round: the ordering cannot fit, and the mod is refused for moving vanilla systems.
pub struct TallyAgainstTheOrderPlugin;

impl Plugin for TallyAgainstTheOrderPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(ReactionTally::default());
		ctx.add_system(SimStage::Zombies, tally_reactions)
			.after(choose_actions)
			.before(apply_goal_changes);
	}
}

/// Replaces the hearing with a system that no longer hands on the responses the goal decision takes.
pub struct HearingWithoutResponsesPlugin;

impl Plugin for HearingWithoutResponsesPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.add_system(SimStage::Zombies, hearing_without_responses).replaces(perceive_hearing);
	}
}

/// Takes the sounds and gives nothing.
pub fn hearing_without_responses(_sounds: In<Sounds>) {}

/// Replaces the hearing with a system that also hands on the notices, which the sight system already makes.
pub struct HearingWithNoticesPlugin;

impl Plugin for HearingWithNoticesPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.add_system(SimStage::Zombies, hearing_with_notices).replaces(perceive_hearing);
	}
}

/// Gives the responses and the notices.
pub fn hearing_with_notices(
	_responses: Out<HearingResponses>,
	_notices: Out<SightNotices>,
) {
}

/// Replaces the hearing of the Zombies stage from a system in the Vision stage.
pub struct HearingFromAnotherStagePlugin;

impl Plugin for HearingFromAnotherStagePlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.add_system(SimStage::Vision, hearing_from_another_stage).replaces(perceive_hearing);
	}
}

/// Does nothing, in the wrong stage.
pub fn hearing_from_another_stage() {}

/// A system nobody registers, for a replacement to name.
pub fn never_registered() {}

/// Replaces a system that no plugin registered.
pub struct ReplacesNothingPlugin;

impl Plugin for ReplacesNothingPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.add_system(SimStage::Zombies, replaces_the_unregistered).replaces(never_registered);
	}
}

/// Does nothing, and says it takes the place of a system that is not there.
pub fn replaces_the_unregistered() {}

/// Two systems that replace each other, in two plugins.
pub struct PingPlugin;

impl Plugin for PingPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.add_system(SimStage::Zombies, ping).replaces(pong);
	}
}

/// The other half of the ring.
pub struct PongPlugin;

impl Plugin for PongPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.add_system(SimStage::Zombies, pong).replaces(ping);
	}
}

/// Replaces `pong`.
pub fn ping() {}

/// Replaces `ping`.
pub fn pong() {}
