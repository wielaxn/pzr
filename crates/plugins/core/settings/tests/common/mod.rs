//! An invented registry for the tests: seven switches over the area tree, two of them nested under one another's
//! area, one per kind and scope combination that matters.

#![allow(dead_code)]

use pz_settings::{Registry, SwitchDecl, SwitchKind, SwitchScope};

pub const COMBAT: SwitchDecl = SwitchDecl {
	registry_id: "Q901",
	slug: "quirk-alpha-swing",
	namespace: "faithful.sim.combat",
	kind: SwitchKind::Quirk,
	description: "Swings come faster after a cancelled attack.",
	scope: SwitchScope::ServerWide,
	restart_required: false,
};
pub const MELEE: SwitchDecl = SwitchDecl {
	registry_id: "Q902",
	slug: "quirk-beta-bleed",
	namespace: "faithful.sim.combat.melee",
	kind: SwitchKind::Quirk,
	description: "Melee wounds bleed one tick longer.",
	scope: SwitchScope::ServerWide,
	restart_required: false,
};
pub const LOOT: SwitchDecl = SwitchDecl {
	registry_id: "Q903",
	slug: "quirk-gamma-loot",
	namespace: "faithful.sim.loot",
	kind: SwitchKind::Quirk,
	description: "Shelves never roll the last item.",
	scope: SwitchScope::ServerWide,
	restart_required: false,
};
pub const SAMPLING: SwitchDecl = SwitchDecl {
	registry_id: "Q904",
	slug: "fix-delta-glare",
	namespace: "faithful.render.sampling",
	kind: SwitchKind::Fix,
	description: "Drop the faint glare around bright sprites.",
	scope: SwitchScope::ClientLocal,
	restart_required: true,
};
pub const STRAYS: SwitchDecl = SwitchDecl {
	registry_id: "Q905",
	slug: "fix-stray-pixels",
	namespace: "faithful.render.cosmetic",
	kind: SwitchKind::Cosmetic,
	description: "Remove stray pixels on a few sprites.",
	scope: SwitchScope::ClientLocal,
	restart_required: false,
};
pub const LAG: SwitchDecl = SwitchDecl {
	registry_id: "Q906",
	slug: "quirk-zeta-lag",
	namespace: "faithful.net",
	kind: SwitchKind::Quirk,
	description: "Corpses lag one update behind.",
	scope: SwitchScope::ServerWide,
	restart_required: false,
};
pub const DATA: SwitchDecl = SwitchDecl {
	registry_id: "Q907",
	slug: "fix-eta-parse",
	namespace: "faithful.data",
	kind: SwitchKind::Fix,
	description: "Read a trailing comma in a script.",
	scope: SwitchScope::ServerWide,
	restart_required: false,
};

/// Two owners' slices, as the start-up code would pass them.
pub const SIM_OWNER: &[SwitchDecl] = &[COMBAT, MELEE, LOOT];
pub const OTHER_OWNER: &[SwitchDecl] = &[SAMPLING, STRAYS, LAG, DATA];

pub fn sample_registry() -> Registry {
	Registry::new(&[SIM_OWNER, OTHER_OWNER]).expect("the sample registry is valid")
}

pub const NO_PAIRS: &[&str] = &[];
