//! The first registry: the three switches that exist in code today, declared here until their owning crates declare
//! them themselves (a later step). Namespaces and scopes are the proposal to confirm when wiring.

use pz_settings::{SwitchDecl, SwitchKind, SwitchScope};

/// Q067, `SpawnSwitches` in `pz-data`. Decides who is spawned where, so the server decides.
pub const SPAWN_LAST_POINT: SwitchDecl = SwitchDecl {
	registry_id: "Q067",
	slug: "quirk-spawn-last-point",
	namespace: "faithful.sim.spawn",
	kind: SwitchKind::Quirk,
	description: "A spawn point is drawn without ever choosing the last point of the list.",
	scope: SwitchScope::ServerWide,
	restart_required: false,
};

/// Q065, `ErosionSwitches::plant_picture_cycle` in `pz-erosion`. Only the picture of a plant changes.
pub const EROSION_PLANT_PICTURE_CYCLE: SwitchDecl = SwitchDecl {
	registry_id: "Q065",
	slug: "quirk-erosion-plant-picture-cycle",
	namespace: "faithful.render.erosion",
	kind: SwitchKind::Quirk,
	description: "Spring and autumn plants show pictures 1, 3, 5, 7 in placement order, not by position.",
	scope: SwitchScope::ClientLocal,
	restart_required: false,
};

/// Q063, the cargo feature `fix-final-pass-filter` in `pz-render-vanilla`. A build feature today, so a restart.
pub const FINAL_PASS_FILTER: SwitchDecl = SwitchDecl {
	registry_id: "Q063",
	slug: "fix-final-pass-filter",
	namespace: "faithful.render.sampling",
	kind: SwitchKind::Fix,
	description: "The final screen pass no longer blurs the whole picture by a sixth of a pixel.",
	scope: SwitchScope::ClientLocal,
	restart_required: true,
};

/// What the example registers.
pub const KNOWN_SWITCHES: &[SwitchDecl] = &[
	SPAWN_LAST_POINT,
	EROSION_PLANT_PICTURE_CYCLE,
	FINAL_PASS_FILTER,
];
