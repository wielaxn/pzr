//! Which profile a mod loads under.
//!
//! The rule, in order:
//! 1. The window contains the base build: the base, with no profile and no cost, whether the layer is on or not.
//! 2. The layer is off (the default): the mod is unavailable, as in the stock (`spec/mods/load-rules.md` A-R1).
//! 3. Otherwise the profile with the lowest patch inside the window: the patch the author wrote the mod for (`versionMin` is the first
//!    patch it works on).
//! 4. No profile fits: the mod is unavailable, as in the stock.

use super::version_profile::Profile;
use super::window::VersionWindow;

/// Whether the old-version layer is on. Off is the faithful behaviour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Layer {
	#[default]
	Off,
	On,
}

/// The API view a mod loads under.
#[derive(Clone, Copy)]
pub enum Pick<'a> {
	/// The base class set, nothing laid over it.
	Base,
	/// The base with this profile laid over it.
	Profile(&'a Profile),
	/// No view fits the window.
	Unavailable,
}

/// The view a mod with `window` loads under, among `profiles`.
pub fn pick_profile<'a>(
	window: VersionWindow,
	profiles: &'a [Profile],
	layer: Layer,
) -> Pick<'a> {
	if window.fits_base() {
		return Pick::Base;
	}
	if layer == Layer::Off {
		return Pick::Unavailable;
	}
	profiles
		.iter()
		.filter(|p| window.contains(p.version))
		.min_by_key(|p| p.version)
		.map_or(Pick::Unavailable, Pick::Profile)
}
