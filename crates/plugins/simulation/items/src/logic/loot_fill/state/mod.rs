//! The state an item has when a fill spawns it (spec: sim/loot-spawning.md LT10 to LT19): worn tools, part-used drainables, rotten, cooked and burnt
//! foods, torn and wet clothing, by the switches of the list. Pure rules: the profile of an item comes in, the draws come from the world's loot stream,
//! and the caller applies the state to the item.

mod apply;
mod clothing;
mod drainables;
mod draws;
mod foods;
mod guns;
mod profiles;
mod weapons;
mod wear;

pub use apply::{SpawnedItem, give_state_at_spawn, load_magazine};
pub use clothing::{ClothingProfile, ClothingState, clothing_at_spawn};
pub use drainables::{DrainableProfile, uses_at_spawn};
pub use foods::{FoodProfile, FoodState, food_at_spawn};
pub use guns::{GunProfile, GunState, gun_at_spawn, spares_at_spawn};
pub use weapons::{ToolProfile, condition_at_spawn};
pub use wear::Wear;
