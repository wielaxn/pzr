//! Ends a save: records what it did and clears the request.

use pz_entities::{In, ResMut};

use crate::ecs::handoffs::{ReadFiles, RewrittenFiles, WrittenFiles};
use crate::ecs::resources::save_report::SaveReport;
use crate::ecs::resources::save_trigger::SaveTrigger;

/// Replaces the report of the last save with this one, counts the save and clears the request.
pub fn report_save(
	read: In<ReadFiles>,
	rewritten: In<RewrittenFiles>,
	written: In<WrittenFiles>,
	mut report: ResMut<SaveReport>,
	mut trigger: ResMut<SaveTrigger>,
) {
	report.saves += 1;
	report.written = written.written.iter().map(|chunk| chunk.pos).collect();
	report.unchanged = rewritten.unchanged.iter().map(|chunk| chunk.pos).collect();
	report.skipped.clear();
	report.skipped.extend(read.unread.iter().cloned());
	report.skipped.extend(rewritten.refused.iter().cloned());
	report.skipped.extend(written.failed.iter().cloned());
	trigger.finish();
}
