//! Animation stage, first: the wait between two melee swings runs down (spec player-combat PA26, weapon-melee WM5).

use pz_actors::MeleeDelay;
use pz_entities::{Res, ResMut};
use pz_time::UpdatePacing;

/// The multiplier an update counts when the game has no pacing to ask.
const STEADY_MULTIPLIER: f32 = 1.0;

/// The delay falls by 0.625 times the update's multiplier, which is 0.5 an update at the live game's 0.8.
pub fn fall_melee_delay(
	pacing: Option<Res<UpdatePacing>>,
	mut delay: ResMut<MeleeDelay>,
) {
	let multiplier = pacing.map_or(STEADY_MULTIPLIER, |pacing| pacing.raw() as f32);
	delay.fall(multiplier);
}
