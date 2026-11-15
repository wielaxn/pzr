//! The inventory and loot windows the Lua made for the first local player, and their tooltips (spec/ui/element-tree.md T37). Only player 0's are recorded.

use std::cell::Cell;

use pz_ui::ElementId;

/// The player the manager records windows for.
pub const RECORDED_PLAYER: i64 = 0;

/// One recorded pair: the inventory window or tooltip and the loot window or tooltip.
pub type PanelPair = (ElementId, ElementId);

// pzr:dev D463 the windows and tooltips of player 0 are recorded but nothing reads them: the question whether the pointer is over the inventory answers nothing yet
#[derive(Debug, Default)]
pub struct InventoryPanels {
	/// The windows of `setPlayerInventory`.
	pub windows: Cell<Option<PanelPair>>,
	/// The tooltips of `setPlayerInventoryTooltip`.
	pub tooltips: Cell<Option<PanelPair>>,
}
