//! Movement stage: the Pain statistic moves toward the part pains, after the added pain has fallen (spec injury-medicine D8, M1;
//! player-danger DG13).

use pz_entities::Query;

use crate::logic::body_health::body_state::BodyHealth;
use crate::logic::body_health::pain_statistic::update_pain;
use crate::logic::body_parts::Injuries;
use crate::logic::extra_stats::ExtraStats;
use crate::logic::moodles::Moodles;

/// Moves every character's Pain statistic and refreshes its Pain moodle on every 120th update.
pub fn update_pain_statistic(
	mut characters: Query<(&Injuries, &BodyHealth, &mut ExtraStats, &mut Moodles)>
) {
	for (injuries, body, extra, moodles) in characters.iter() {
		if body.death.dead {
			continue;
		}
		update_pain(injuries, extra, moodles, body.updates);
	}
}
