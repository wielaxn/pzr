//! The strength a stage works towards and the shape of its curve (spec weather WP8).

use crate::logic::hump::cosine_blend;

use super::stage_kind::StageKind;

/// Where a stage's strength ends up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EndsAt {
	/// The stage's own target.
	OwnTarget,
	/// The next stage's target.
	NextTarget,
	Zero,
}

/// The target of a stage as a share of the front strength; the blizzard and the tropical storm go to full strength whatever the front.
fn target_share(kind: StageKind) -> Option<f32> {
	match kind {
		StageKind::Start | StageKind::Intermezzo => Some(0.0),
		StageKind::Showers | StageKind::Moderate => Some(0.5),
		StageKind::Clearing | StageKind::Drizzle => Some(0.25),
		StageKind::HeavyPrecip | StageKind::Storm | StageKind::IntroStorm => Some(1.0),
		StageKind::Blizzard | StageKind::TropicalStorm => None,
	}
}

fn ends_at(kind: StageKind) -> EndsAt {
	match kind {
		StageKind::Start
		| StageKind::Showers
		| StageKind::Moderate
		| StageKind::Drizzle
		| StageKind::Intermezzo => EndsAt::NextTarget,
		StageKind::Clearing => EndsAt::Zero,
		StageKind::HeavyPrecip
		| StageKind::Storm
		| StageKind::IntroStorm
		| StageKind::Blizzard
		| StageKind::TropicalStorm => EndsAt::OwnTarget,
	}
}

/// The strength the stage works towards.
pub fn stage_target(
	kind: StageKind,
	front_strength: f32,
) -> f32 {
	target_share(kind).map_or(1.0, |share| share * front_strength)
}

/// The strength at the end of the stage; the last stage of a period (no next) ends at 0.
pub fn stage_end_value(
	kind: StageKind,
	front_strength: f32,
	next: Option<StageKind>,
) -> f32 {
	match ends_at(kind) {
		EndsAt::OwnTarget => stage_target(kind, front_strength),
		EndsAt::NextTarget => next.map_or(0.0, |next| stage_target(next, front_strength)),
		EndsAt::Zero => 0.0,
	}
}

/// The strength part way through a stage: from the entry value to the target in the first half and from the end value back to the target
/// in the second, each a cosine blend; the start-up has no middle and goes straight from the entry value to its end value.
pub fn strength_in_stage(
	kind: StageKind,
	progress: f64,
	entry: f32,
	target: f32,
	end: f32,
) -> f32 {
	let (entry, target, end) = (f64::from(entry), f64::from(target), f64::from(end));
	if kind == StageKind::Start {
		return cosine_blend(progress, entry, end) as f32;
	}
	if progress < 0.5 {
		cosine_blend(2.0 * progress, entry, target) as f32
	} else {
		cosine_blend(2.0 - 2.0 * progress, end, target) as f32
	}
}
