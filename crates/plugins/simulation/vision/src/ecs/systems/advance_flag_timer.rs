//! The timer that renews each looking viewer's flags.

use pz_entities::{Query, Res, Time};

use crate::logic::look::ViewHistory;
use crate::logic::refresh::FlagTimer;
use crate::logic::tunables::VisionTunables;

/// Passes one update on every looking viewer's flag timer; when a renewal is due it takes the view the renewal works from out of the history (VS1 a, b).
// pzr:dev D600 the flags are renewed on the run's own clock, one renewal every 1/lightFPS seconds of updates, from the view 90 ms before it
pub fn advance_flag_timer(
	time: Res<Time>,
	tunables: Res<VisionTunables>,
	mut viewers: Query<(&ViewHistory, &mut FlagTimer)>,
) {
	let update_seconds = time.delta();
	let age = tunables.look.age_updates(update_seconds);
	for (history, timer) in viewers.iter() {
		timer.advance(update_seconds, tunables.look.refresh_period_seconds());
		if !timer.is_due() {
			continue;
		}
		if let Some(moment) = history.before(age) {
			timer.renewed_from(moment);
		}
	}
}
