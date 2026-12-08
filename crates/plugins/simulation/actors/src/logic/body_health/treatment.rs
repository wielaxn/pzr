//! What the calls that treat a part do to its state (spec injury-medicine D4, D5, D7; player-danger DG13a): a bandage, stitches and a splint.

use crate::logic::body_parts::PartInjury;
use crate::logic::body_parts::short_text::ShortText;

/// D4: puts a bandage on the part or takes it off. A bandage clears the bleeding flag and the cut flag; the wound's times go on (a bandaged cut
/// reads cut time 15 and no cut flag, measured: probe i13). The bandage's experience is due no more.
pub fn set_bandaged(
	injury: &mut PartInjury,
	bandaged: bool,
	life: f32,
	alcoholic: bool,
	kind: &str,
) {
	injury.bandaged = bandaged;
	injury.bandage_life = life;
	injury.bandage_alcoholic = alcoholic;
	injury.bandage_type = ShortText::new(kind);
	if bandaged {
		injury.bleeding = false;
		injury.cut = false;
		injury.bandage_xp_due = false;
	}
}

/// D5: stitches the part or opens them. A stitched wound has no bleeding time and its bleeding flag clears; the cut flag stays. The stitches'
/// experience is due no more.
pub fn set_stitched(injury: &mut PartInjury, stitched: bool) {
	injury.stitched = stitched;
	if stitched {
		injury.bleeding_time = 0.0;
		injury.bleeding = false;
		injury.stitch_xp_due = false;
	}
}

/// D7: splints the part with a splint of `factor`, or takes the splint off. The splint's experience is due no more.
pub fn set_splint(injury: &mut PartInjury, splinted: bool, factor: f32) {
	injury.splinted = splinted;
	injury.splint_factor = factor;
	if splinted {
		injury.splint_xp_due = false;
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	// ledger: sim.body.treatment.001
	// spec D4 (probe i13: a cut of time 15 and bleeding time 4, bandaged with life 4): the bleeding and cut flags clear, the times stay, the
	// bandage is clean.
	#[test]
	fn a_bandage_clears_the_flags_and_keeps_the_times() {
		let mut part = PartInjury {
			cut: true,
			cut_time: 15.0,
			bleeding: true,
			bleeding_time: 4.0,
			bandage_xp_due: true,
			..PartInjury::default()
		};
		set_bandaged(&mut part, true, 4.0, false, "Bandage");
		assert!(part.bandaged && !part.cut && !part.bleeding && !part.bandage_xp_due);
		assert_eq!(
			(part.cut_time, part.bleeding_time, part.bandage_life),
			(15.0, 4.0, 4.0)
		);
		assert!(!part.bandage_is_dirty());
		assert_eq!(part.bandage_type.as_str(), "Bandage");
	}

	// spec D5 (probe i13: the stitched flag): no bleeding time, no bleeding flag, the cut flag stays.
	#[test]
	fn stitches_end_the_bleeding_and_keep_the_cut() {
		let mut part = PartInjury {
			cut: true,
			cut_time: 15.0,
			bleeding: true,
			bleeding_time: 4.0,
			..PartInjury::default()
		};
		set_stitched(&mut part, true);
		assert!(part.stitched && part.cut && !part.bleeding);
		assert_eq!(part.bleeding_time, 0.0);
	}
}
