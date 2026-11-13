//! The timing span of the `log-profile` feature.

use std::time::Instant;

use crate::call_site::CallSite;
use crate::compiled_level::PROFILE_ENABLED;
use crate::global::dispatch;
use crate::set_mask::SetMask;

/// Writes how long it lived when it is dropped, at `trace`, if the build has `log-profile` and some output wants the site.
#[must_use = "a span measures until it is dropped"]
pub struct SpanGuard {
	live: Option<(&'static CallSite, SetMask, &'static str, Instant)>,
}

impl SpanGuard {
	/// Starts a span; it is empty (one constant test) in a build without `log-profile`.
	#[doc(hidden)]
	pub fn enter(site: &'static CallSite, name: &'static str) -> SpanGuard {
		if !PROFILE_ENABLED {
			return SpanGuard { live: None };
		}
		let mask = site.wanted_by();
		SpanGuard {
			live: (!mask.is_empty()).then(|| (site, mask, name, Instant::now())),
		}
	}
}

impl Drop for SpanGuard {
	fn drop(&mut self) {
		if let Some((site, mask, name, start)) = self.live.take() {
			dispatch(
				site,
				mask,
				format_args!("span {name} took {} us", start.elapsed().as_micros()),
			);
		}
	}
}
