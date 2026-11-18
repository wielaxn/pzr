//! The squares of the world as the map files place them, and what the player sees of them.
//!
//! - [`RenderWorld`] reads the squares of a `pz-world` world through its `WorldView` and applies the rules only the picture needs;
//!   [`open_world`] builds a world from an install. The world is loaded by its owner (the harness or the client), never here.
//! - [`vision`] is the field of view: which squares are lit for the player (spec `spec/render/visibility.md` F1).
//! - [`lamps`] finds the lit lamps whose second sprite is drawn over the square (lighting.md Li7).
//! - [`stacking`] and [`tile_facts`] lift objects that stand on tables (objects.md P2) and find the tiles of the late
//!   furniture pass (T1).
//! - [`levels`] decides which levels and buildings are drawn (visibility.md L1, B1).

mod contents;
pub mod cutaway;
mod cutaway_facts;
mod cutaway_map;
mod door_skins;
pub mod door_states;
mod gate_models;
mod lamp_field_cache;
mod lamps;
mod levels;
mod light_facts;
mod light_lamps;
mod neutral_lists;
mod open;
mod overlays;
mod passes;
mod peek_edges;
mod player_sight;
mod render_world;
mod roles;
mod sight_cache;
mod snow_ground;
mod swing_models;
mod square_cache;
mod stacking;
mod tile_facts;
pub mod trees;
pub mod vision;

pub use snow_ground::SnowGround;
pub use contents::{
	DrawnOverlay, DrawnSprite, ObjectLook, ObjectSprites, SquareContents,
	keep_list_order_after_late_sprites,
};
pub use cutaway_facts::WorldSquare;
pub use cutaway_map::{
	Area, GivenSight, ModelledSight, ModelledSightWithGivenCanSee, SightSource, build_square_map,
};
pub use door_skins::DoorSkins;
pub use gate_models::GateModels;
pub use swing_models::SwingModels;
pub use lamp_field_cache::{LampField, LampFieldCache, LampFieldKey};
pub use levels::{LevelPlan, plan_levels};
pub use light_facts::ChunkLightFacts;
pub use light_lamps::{LampFact, LampKind};
pub use neutral_lists::{ListRules, NeutralChunk, NeutralLists, NeutralSlot, SquareSprites};
pub use open::{
	ChangedCurtain, WorldOpenError, add_roof_floors_over_player, draw_curtains_shut, open_recipe,
	open_world,
};
pub use passes::DrawPass;
pub use player_sight::{LevelSightSquares, level_sight_squares, player_cone};
pub use pz_world::{
	BasementSource, ErosionSetup, ErosionSwitches, HighlightLook, ObjectHighlight, ObjectSwing, OutlineLook, SharedTerrain, SquareArea, SquarePos, StartDate, WorldLoad,
	WorldMap, WorldRecipe, WorldSeed, WorldView,
};
pub use render_world::{OpenDoors, RenderTables, RenderWorld};
pub use roles::{Edge, ObjectRole, Opening};
pub use square_cache::SquareFactsCache;
pub use stacking::height_offsets;
pub use tile_facts::{StackFacts, TileGeometry};
