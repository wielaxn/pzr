//! Characters stage: the moodle levels follow the body statistics (spec body-skills M1).

use pz_entities::Query;

use crate::logic::moodles::Moodles;
use crate::logic::stats::BodyStats;

/// Works out every character's moodle levels from its statistics as they stand at the start of the update.
pub fn refresh_moodles(mut characters: Query<(&BodyStats, &mut Moodles)>) {
	for (stats, moodles) in characters.iter() {
		moodles.refresh(stats);
	}
}
