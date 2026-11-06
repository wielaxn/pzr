//! The first registry: the two switches of crates that do not declare their own yet, declared here until their owning crates
//! declare them themselves (a later step). The render switches are declared by `pz-render-shared` (`switches.rs`); print them with
//! `cargo run -p pz-render-shared --example render_settings`. Namespaces and scopes are the proposal to confirm when wiring.

use pz_settings::{SwitchDecl, SwitchKind, SwitchScope};

/// Q067, `SpawnSwitches` in `pz-world`. Decides who is spawned where, so the server decides.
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

/// What the example registers.
pub const KNOWN_SWITCHES: &[SwitchDecl] = &[SPAWN_LAST_POINT, EROSION_PLANT_PICTURE_CYCLE];
