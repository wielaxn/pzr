//! The names of the actions the stock binds keys to (the ids of the Lua-visible `KeybindId` list, `spec/ui/input.md` I28: 83 base names).
//!
//! The stock's key bindings file names each of them; this list is here for the one-source rule: an action of ours must not be called
//! what the stock calls one of its own, because the stock's file is where that binding lives.

/// The 83 base binding names, in the order the stock's file lists them (its sections: Player Control, Combat, Vehicle, UI, Hotkeys,
/// Multiplayer, Voice, NPC Interaction, Audio, Debug, Search Mode). Mods add more at run time; those are not listed.
pub const STOCK_BINDING_NAMES: &[&str] = &[
	"Forward",
	"Backward",
	"Left",
	"Right",
	"Run",
	"Interact",
	"Sprint",
	"Rotate building",
	"Toggle mode",
	"CancelAction",
	"WalkTo",
	"ReleaseRope",
	"SitOnGround",
	"Attack/Click",
	"Crouch",
	"Aim",
	"Melee",
	"Rack Firearm",
	"ReloadWeapon",
	"SharpenWeapon",
	"ManualFloorAtk",
	"StartVehicleEngine",
	"Brake",
	"CruiseControl",
	"ToggleVehicleHeadlights",
	"VehicleHeater",
	"VehicleMechanics",
	"VehicleHorn",
	"VehicleRadialMenu",
	"VehicleSwitchSeat",
	"Toggle UI",
	"Crafting UI",
	"Building UI",
	"Main Menu",
	"Toggle Inventory",
	"Toggle Skill Panel",
	"Toggle Health Panel",
	"Toggle Info Panel",
	"Toggle Clothing Protection Panel",
	"Toggle Moveable Panel Mode",
	"Map",
	"AnimalRadialMenu",
	"Take screenshot",
	"Toggle Survival Guide",
	"Display FPS",
	"Pause",
	"Normal Speed",
	"Fast Forward x1",
	"Fast Forward x2",
	"Fast Forward x3",
	"PanCamera",
	"Zoom in",
	"Zoom out",
	"Hotbar 1",
	"Hotbar 2",
	"Hotbar 3",
	"Hotbar 4",
	"Hotbar 5",
	"Hotbar 6",
	"Hotbar 7",
	"Hotbar 8",
	"Equip/Turn On/Off Light Source",
	"DropBothHeldItems",
	"DropPrimaryHeldItem",
	"DropSecondaryHeldItem",
	"DropWornBag",
	"DropBothHeldItemsAndWornBag",
	"GrabCorpse",
	"Toggle Safety",
	"Toggle chat",
	"Alt toggle chat",
	"Switch chat stream",
	"Enable voice transmit",
	"Shout",
	"Emote",
	"Toggle Music",
	"Toggle Lua Debugger",
	"ToggleLuaConsole",
	"ToggleGodModeInvisible",
	"ToggleModelsEnabled",
	"ToggleAnimationText",
	"ToggleOldRenderer",
	"Toggle Search Mode",
];

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_spec_counts_83_base_names_and_no_name_repeats() {
		assert_eq!(STOCK_BINDING_NAMES.len(), 83, "spec/ui/input.md I28");
		let mut sorted = STOCK_BINDING_NAMES.to_vec();
		sorted.sort_unstable();
		sorted.dedup();
		assert_eq!(sorted.len(), 83);
	}
}
