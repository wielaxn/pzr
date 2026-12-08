//! Zombies stage (fight): the reports the clients posted since the last tick are handed on, in the order posted.

use pz_actors::WeaponHits;
use pz_entities::{Out, ResMut};

use crate::ecs::handoffs::{ReportedHits, ReportedThumps};
use crate::ecs::resources::fight_reports::FightReports;

/// Empties the report queue into the tick's lists of hits and thumps.
pub fn take_fight_reports(
	mut queue: ResMut<FightReports>,
	mut swings: ResMut<WeaponHits>,
	mut hits: Out<ReportedHits>,
	mut thumps: Out<ReportedThumps>,
) {
	let (reported_hits, reported_thumps) = queue.take_all();
	hits.0.extend(reported_hits);
	// pzr:dev D1571 the hits of a swing reach the zombie in the next update's Zombies stage, one update after the collision moment (the original applies them in that update)
	hits.0.append(&mut swings.0);
	thumps.0.extend(reported_thumps);
}
