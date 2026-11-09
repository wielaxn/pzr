//! What a switch is: its names, its place in the namespace tree, its kind and who decides it.
//!
//! The crate that owns a switch declares it as plain constant data and hands the slice to the registry at start-up.
//! This crate never names a domain crate.

/// What turning the switch on does, which fixes its value under the faithful and clean settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwitchKind {
	/// An emergent quirk of the original that we add on purpose. On to reproduce the original.
	Quirk,
	/// A fix of a defect of the original. On to apply the fix.
	Fix,
	/// A fix that only changes how something looks. On to apply the fix.
	Cosmetic,
	/// An option the original does not offer, such as a look that imitates part of the original's picture on top of the cleaner one.
	/// Off in every profile; a settings file or the command line turns it on.
	Extra,
	/// A choice about how the game is controlled (a key held or toggled), not a fix and not a quirk. The same value in every profile,
	/// the one inside: `Option(true)` is on, `Option(false)` is off; the declaring crate sets it to the original's own default.
	Option(bool),
}

impl SwitchKind {
	/// The value that reproduces the original: quirk patches on, fixes off, an option at its own default.
	pub const fn faithful_value(self) -> bool {
		match self {
			SwitchKind::Quirk => true,
			SwitchKind::Option(on) => on,
			SwitchKind::Fix | SwitchKind::Cosmetic | SwitchKind::Extra => false,
		}
	}

	/// The value of the clean core: quirk patches off, fixes on, extras off, an option at its own default.
	pub const fn clean_value(self) -> bool {
		match self {
			SwitchKind::Fix | SwitchKind::Cosmetic => true,
			SwitchKind::Option(on) => on,
			SwitchKind::Quirk | SwitchKind::Extra => false,
		}
	}

	/// The word the list and the settings file use.
	pub const fn name(self) -> &'static str {
		match self {
			SwitchKind::Quirk => "quirk",
			SwitchKind::Fix => "fix",
			SwitchKind::Cosmetic => "cosmetic",
			SwitchKind::Extra => "extra",
			SwitchKind::Option(_) => "option",
		}
	}
}

/// Who decides the value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwitchScope {
	/// The server decides and sends the value to joining clients. A client never overrides it.
	ServerWide,
	/// Each client decides for itself.
	ClientLocal,
}

impl SwitchScope {
	/// The word the list uses.
	pub const fn name(self) -> &'static str {
		match self {
			SwitchScope::ServerWide => "server-wide",
			SwitchScope::ClientLocal => "client-local",
		}
	}
}

/// One row of the registry (`docs/parity/fixes.md`), declared by the crate that owns the behaviour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwitchDecl {
	/// The permanent registry id, such as `Q067`.
	pub registry_id: &'static str,
	/// The switch name used in the settings file and on the command line, such as `quirk-spawn-last-point`.
	pub slug: &'static str,
	/// The leaf namespace, such as `faithful.sim.spawn`. It must be under `faithful`.
	pub namespace: &'static str,
	/// Quirk, fix or cosmetic.
	pub kind: SwitchKind,
	/// One line, in gameplay terms, for the list and the Engine page.
	pub description: &'static str,
	/// Server-wide or client-local.
	pub scope: SwitchScope,
	/// True when a change needs a restart to take effect (for example a switch that is also a build feature).
	pub restart_required: bool,
}
