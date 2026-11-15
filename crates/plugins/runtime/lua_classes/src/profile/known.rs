//! The profiles that exist. None yet: a profile needs the API of its patch, which comes from a signature crawl of that build
//! (`docs/design/lua.md`, "Version profiles"). The first one is added here as a function that returns it.

use super::version_profile::Profile;

/// Every profile the engine ships, one per patch other than the base.
pub fn known_profiles() -> Vec<Profile> {
	Vec::new()
}
