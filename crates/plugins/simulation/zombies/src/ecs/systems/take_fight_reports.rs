//! Zombies stage (fight): the reports the clients posted since the last tick are handed on, in the order posted.

use pz_entities::{Out, ResMut};

use crate::ecs::handoffs::{ReportedHits, ReportedLandings, ReportedThumps};
use crate::ecs::resources::fight_reports::FightReports;

/// Empties the report queue into the tick's lists of hits, landings and thumps.
pub fn take_fight_reports(
	mut queue: ResMut<FightReports>,
	mut hits: Out<ReportedHits>,
	mut landings: Out<ReportedLandings>,
	mut thumps: Out<ReportedThumps>,
) {
	let (reported_hits, reported_landings, reported_thumps) = queue.take_all();
	hits.0.extend(reported_hits);
	landings.0.extend(reported_landings);
	thumps.0.extend(reported_thumps);
}
