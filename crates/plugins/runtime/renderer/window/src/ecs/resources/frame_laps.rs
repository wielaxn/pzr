//! The steps of one pass of the loop, for the timing log.

use pz_render_shared::stopwatch::Stopwatch;

/// Times the steps of the pass in progress; the program starts a new one for every pass.
pub struct FrameLaps(pub Stopwatch);

impl Default for FrameLaps {
	fn default() -> FrameLaps {
		FrameLaps(Stopwatch::start())
	}
}
