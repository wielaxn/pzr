//! The native set's filter: one question per call site and generation (task L2 fills it with the glob matcher over the five facts).

use crate::call_site::CallSite;
use crate::level::Level;

/// Decides whether the native set wants a call site. Asked once per site and generation, never per message.
pub trait SourceFilter: Send + Sync + std::fmt::Debug {
	/// True when calls at this site are written.
	fn allows(&self, site: &CallSite) -> bool;
}

/// Lets through every site whose level is at or above the given one in importance.
#[derive(Debug, Clone, Copy)]
pub struct LevelFilter(pub Level);

impl SourceFilter for LevelFilter {
	fn allows(&self, site: &CallSite) -> bool {
		site.source().level.passes(self.0)
	}
}
