//! What follows a wound that got through at once: the Pain burst and the extra body update (spec player-danger DG1, DG7 (3)).

use pz_core::WorldRng;

use crate::logic::body_health::body_state::BodyHealth;
use crate::logic::body_health::pain_statistic::update_pain;
use crate::logic::body_health::update::update_body_once;
use crate::logic::body_parts::Injuries;
use crate::logic::extra_stats::{ExtraStat, ExtraStats};
use crate::logic::moodles::Moodles;

/// The body the landing wounded, and the world's pace and wound infection option the body update reads.
pub struct LandedBody<'a> {
	pub injuries: &'a mut Injuries,
	pub body: &'a mut BodyHealth,
	pub moodles: &'a mut Moodles,
	pub extra: &'a mut ExtraStats,
	pub multiplier: f64,
	pub wound_infection_factor: f32,
}

/// DG7 (3): the burst is added to the Pain statistic (whether the stock adds or sets it is not measured: all its landings started near 0).
/// DG1: one extra body update runs at once, so the wound's first update comes at the landing, and the Pain statistic follows: it keeps a
/// bite's and a laceration's burst and cuts a scratch's down to the part's target when that is lower.
pub fn apply_landing_aftermath(landed: LandedBody<'_>, pain_burst: f32, rng: &mut WorldRng) {
	let LandedBody {
		injuries,
		body,
		moodles,
		extra,
		multiplier,
		wound_infection_factor,
	} = landed;
	extra.set(
		ExtraStat::Pain,
		f64::from(extra.get(ExtraStat::Pain) + pain_burst),
	);
	update_body_once(
		injuries,
		body,
		moodles,
		extra,
		multiplier,
		wound_infection_factor,
		rng,
	);
	update_pain(injuries, extra, moodles, body.updates);
}
