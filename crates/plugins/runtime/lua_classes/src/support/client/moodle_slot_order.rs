//! The order of the moodle slots, top to bottom (spec/ui/body-and-moodles.md BM1, section 6 P6.2).

use super::moodle_kind::MoodleKind;

/// The relative order the stock showed in 3 of 3 sessions for these five (probe d6b): Injured, Sick, Bleeding, Panic, Pain. The places of the other kinds were not
/// measured.
const MEASURED_ORDER: [MoodleKind; 5] = [
	MoodleKind::Injured,
	MoodleKind::Sick,
	MoodleKind::Bleeding,
	MoodleKind::Panic,
	MoodleKind::Pain,
];

/// Where a kind stands in the slot order: the measured five first, then every other kind in the stock's list order.
pub fn slot_rank(kind: MoodleKind) -> usize {
	match MEASURED_ORDER.iter().position(|measured| *measured == kind) {
		Some(place) => place,
		None => MEASURED_ORDER.len() + kind.index(),
	}
}

/// The shown kinds sorted into slot order.
pub fn in_slot_order(mut shown: Vec<MoodleKind>) -> Vec<MoodleKind> {
	shown.sort_by_key(|kind| slot_rank(*kind));
	shown
}

#[cfg(test)]
mod tests {
	use super::*;

	// ledger: ui.body.moodle.layout.001
	// spec P6.2: Injured, Sick, Bleeding, Panic, Pain top to bottom whatever the order they were set in; other kinds follow.
	#[test]
	fn the_measured_five_keep_the_stocks_order_and_the_rest_follow() {
		let set_in_order = vec![
			MoodleKind::Pain,
			MoodleKind::Hungry,
			MoodleKind::Bleeding,
			MoodleKind::Sick,
			MoodleKind::Injured,
			MoodleKind::Panic,
		];
		assert_eq!(
			in_slot_order(set_in_order),
			vec![
				MoodleKind::Injured,
				MoodleKind::Sick,
				MoodleKind::Bleeding,
				MoodleKind::Panic,
				MoodleKind::Pain,
				MoodleKind::Hungry,
			]
		);
	}
}
