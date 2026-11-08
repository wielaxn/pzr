//! The reaction-tally mod: a system that counts the reactions to sounds and is ordered against systems of the zombies. It reads and
//! writes nothing of the simulation.
//!
//! [`ReactionTallyPlugin`] orders it after the system that decides the goals only. [`TallyBeforeGoalsPlugin`] also orders it before the
//! system that applies the goals, which fits between the two: the vanilla systems keep their order, because a mod's ordering can never
//! move one vanilla system against another (ecs.md section 41.3). An ordering that does not fit is refused
//! ([`crate::broken::TallyAgainstTheOrderPlugin`]).

use pz_entities::{In, Plugin, PluginCtx, Query, ResMut};
use pz_stages::SimStage;
use pz_zombies::Mind;
use pz_zombies::ecs::handoffs::HearingResponses;
use pz_zombies::ecs::systems::apply_goal_changes::apply_goal_changes;
use pz_zombies::ecs::systems::decide_goal::decide_goal;

/// How many reactions to sounds the zombies had, and how many zombies were free at the time.
#[derive(Debug, Default, PartialEq)]
pub struct ReactionTally {
	/// Reactions counted over all ticks.
	pub reactions: u64,
	/// Free zombies counted at the same moments, summed over ticks.
	pub free_zombies: u64,
}

/// Adds the tally after the deciding of the zombies' goals.
pub struct ReactionTallyPlugin;

impl Plugin for ReactionTallyPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(ReactionTally::default());
		ctx.add_system(SimStage::Zombies, tally_reactions).after(decide_goal);
	}
}

/// Adds the tally between the deciding and the applying of the zombies' goals, where it fits without moving a vanilla system.
pub struct TallyBeforeGoalsPlugin;

impl Plugin for TallyBeforeGoalsPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(ReactionTally::default());
		ctx.add_system(SimStage::Zombies, tally_reactions)
			.after(decide_goal)
			.before(apply_goal_changes);
	}
}

/// Counts this tick's reactions to sounds and the free zombies, before the goals change.
pub fn tally_reactions(
	heard: In<HearingResponses>,
	mut minds: Query<&Mind>,
	mut tally: ResMut<ReactionTally>,
) {
	tally.reactions += heard.0.len() as u64;
	tally.free_zombies += minds.iter().filter(|mind| mind.is_free()).count() as u64;
}
