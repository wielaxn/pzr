//! Zombies stage: a free zombie goes after the player it noticed, or else reacts to the sound it heard (noise-hearing N6, sight S1).

use pz_entities::{In, Out};

use crate::ecs::handoffs::{GoalChange, GoalChanges, HearingResponses, SightNotices};

/// Turns what the zombies noticed and heard into goal changes: sight first, then hearing. A zombie that noticed a player was left
/// out of the hearing responses, so no zombie has two changes.
pub fn decide_goal(
	notices: In<SightNotices>,
	heard: In<HearingResponses>,
	mut changes: Out<GoalChanges>,
) {
	for (zombie, player) in &notices.0 {
		changes.0.push((*zombie, GoalChange::Notice(*player)));
	}
	for (zombie, response) in &heard.0 {
		changes.0.push((*zombie, GoalChange::Hear(*response)));
	}
}
