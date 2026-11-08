//! Records that describe a character: the survivor description, the human visual, the
//! statistics and the worn-item lists. Players, dead bodies and mannequins share them
//! (spec save.character.head.001).

mod description;
mod statistics;
mod visual;
mod worn;

pub use description::{PerkBoost, SurvivorDescription};
pub use statistics::{STATISTIC_COUNT, STATISTIC_ORDER, Statistic, Statistics};
pub use visual::HumanVisual;
pub use worn::{CarriedItems, MAX_WORN_ITEMS, WornItem};
