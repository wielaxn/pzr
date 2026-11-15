//! Version profiles: the API of another patch of the game as data laid over the base class set.
//!
//! An extension, off by default. The faithful API and the API of the pinned build are the base alone: no profile is
//! consulted and nothing is copied. A mod written for another patch can be loaded under a [`Profile`], a list of [`Change`]s (rename,
//! hide, move, replace a method, shim a class) that is applied to a copy of the base classes ([`class_edit`]) and to the surface list
//! ([`surface_edit`]), so the placeholders follow it too. The classes stay the single source; a profile never holds one except as a shim.
//!
//! Which profile a mod loads under: [`pick::pick_profile`] from its [`window::VersionWindow`]. The hook-up point for the mod loader:
//! build the window from the `versionMin` and `versionMax` bounds (`VersionBound::number()` of `pz-content`), call `pick_profile`, and
//! install the API with `SimApi::under_profile` for a `Pick::Profile`, `SimApi::new` for a `Pick::Base`.

// pzr:ext D359 a mod written for another patch can see that patch's API (renames, hides, moves, shims over the base); the faithful API is the base alone
pub mod change;
pub mod class_edit;
pub mod known;
pub mod pick;
pub mod surface_edit;
pub mod version_profile;
pub mod window;

pub use change::{Change, ClassMaker, MethodMaker};
pub use class_edit::ApiSet;
pub use known::known_profiles;
pub use pick::{Layer, Pick, pick_profile};
pub use version_profile::Profile;
pub use window::VersionWindow;
