//! Erosion: how the natural ground of the world is dressed with grass, plants, bushes and trees, and how they change
//! with the erosion clock and the date. Rules: `spec/data/erosion.md` (ledger rows `data.erosion.*`).
//!
//! Nothing here is random at run time. Every choice follows from the square's position (a fixed 90 by 90 draw table,
//! a layered noise and a soil class), the objects the map leaves on the square, the erosion clock and the date.
//!
//! - [`draw_table`]: the draw table of the user's install, loaded from the prepare step's file and refused when wrong.
//! - [`noise`], [`tables`], [`position`], [`kinds`]: the numbers of a position (R1 to R7) and the small spec tables.
//! - [`decision`], [`record`]: which growth a square gets (R10 to R23) and how the clock shows it (R50).
//! - [`display_season`], [`bloom`], [`pictures`], [`plant_pictures`]: the pictures (R30 to R39).
//! - [`square`], [`chunk`]: one square over time, and the chunk-load hook.
//! - [`calendar`], [`season`], [`clock`]: the date and the erosion clock (R40 to R53).
//!
//! Walls, street cracks, flower beds, wall vines and snow are not covered yet (questions in `spec/QUESTIONS.md`).

pub mod bloom;
pub mod calendar;
pub mod category;
pub mod chunk;
pub mod clock;
pub mod decision;
pub mod display_season;
pub mod draw_table;
pub mod error;
pub mod kinds;
pub mod noise;
pub mod pictures;
pub mod plant_pictures;
pub mod position;
pub mod record;
pub mod season;
pub mod square;
pub mod tables;
mod tsv;

pub use category::Category;
pub use error::ErosionError;
pub use position::ErosionTables;
