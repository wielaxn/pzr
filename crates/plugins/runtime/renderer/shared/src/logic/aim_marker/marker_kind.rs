//! Which marker the aiming player gets: the ring, the firearm reticle or none (spec render.aimring.show.001, AR1, AR3, AR4, AR15).

/// What is drawn at the aim point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkerKind {
	None,
	Ring,
	Reticle,
}

/// What decides the marker of a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarkerSituation {
	/// The player's aiming flag in this frame.
	pub aiming: bool,
	pub dead: bool,
	pub paused: bool,
	/// The hands hold an aimed firearm.
	pub aimed_firearm: bool,
	/// The option `iso_cursor` (0 is off).
	pub iso_cursor: u32,
}

/// The marker of the frame: none unless the player aims, is alive and the game runs; the reticle for an aimed firearm (the ring option does
/// not stop it); otherwise the ring unless the option is off.
pub fn marker_kind(situation: MarkerSituation) -> MarkerKind {
	if !situation.aiming || situation.dead || situation.paused {
		return MarkerKind::None;
	}
	if situation.aimed_firearm {
		return MarkerKind::Reticle;
	}
	if situation.iso_cursor == 0 {
		return MarkerKind::None;
	}
	MarkerKind::Ring
}

#[cfg(test)]
mod tests {
	use super::*;

	fn aiming() -> MarkerSituation {
		MarkerSituation {
			aiming: true,
			dead: false,
			paused: false,
			aimed_firearm: false,
			iso_cursor: 5,
		}
	}

	#[test]
	fn a_pistol_with_the_flag_on_is_the_reticle_and_a_bat_the_ring() {
		let pistol = MarkerSituation {
			aimed_firearm: true,
			..aiming()
		};
		assert_eq!(marker_kind(pistol), MarkerKind::Reticle);
		assert_eq!(marker_kind(aiming()), MarkerKind::Ring);
	}

	#[test]
	fn with_the_flag_off_nothing_is_drawn() {
		let off = MarkerSituation {
			aiming: false,
			..aiming()
		};
		assert_eq!(marker_kind(off), MarkerKind::None);
		let pistol_off = MarkerSituation {
			aimed_firearm: true,
			..off
		};
		assert_eq!(marker_kind(pistol_off), MarkerKind::None);
	}

	#[test]
	fn a_dead_player_and_a_paused_game_draw_nothing() {
		let dead = MarkerSituation {
			dead: true,
			..aiming()
		};
		let paused = MarkerSituation {
			paused: true,
			..aiming()
		};
		assert_eq!((marker_kind(dead), marker_kind(paused)), (MarkerKind::None, MarkerKind::None));
	}

	#[test]
	fn the_ring_option_off_stops_the_ring_and_not_the_reticle() {
		let ring_off = MarkerSituation {
			iso_cursor: 0,
			..aiming()
		};
		assert_eq!(marker_kind(ring_off), MarkerKind::None);
		let pistol = MarkerSituation {
			aimed_firearm: true,
			..ring_off
		};
		assert_eq!(marker_kind(pistol), MarkerKind::Reticle);
	}
}
