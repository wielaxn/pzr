//! Characters stage: the moodle levels follow the body statistics (spec body-skills M1, body-and-moodles BM7).

use pz_entities::Query;

use crate::logic::body_health::sick_moodle::refresh_sick_moodle;
use crate::logic::extra_stats::ExtraStats;
use crate::logic::moodles::Moodles;
use crate::logic::stats::BodyStats;

/// Works out every character's moodle levels from its statistics as they stand at the start of the update. The Sick moodle also follows the
/// apparent infection of a character that has the extra statistics.
pub fn refresh_moodles(mut characters: Query<(&BodyStats, Option<&ExtraStats>, &mut Moodles)>) {
	for (stats, extra, moodles) in characters.iter() {
		moodles.refresh(stats);
		if let Some(extra) = extra {
			refresh_sick_moodle(stats, extra, moodles);
		}
	}
}
