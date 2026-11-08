//! The pure rules of pathfinding: no world of our own, no resources, no scheduler. The rules of `pz-nav` with
//! the module paths edited; `WorldNavView` still reads the `WorldView` trait until the world
//! plugin is ported.

pub mod arena;
mod chunk_hash;
mod clearance;
pub mod collision;
mod finder;
mod hull;
mod queue;
mod request;
mod route;
mod search;
mod searcher;
mod squares;
mod steps;
mod tunables;
mod view;
mod world_square;
mod world_view;

pub use finder::{MAX_SEARCH_SIDE_SQUARES, PathFinder, SEARCH_MARGIN_SQUARES};
pub use queue::{
	ANSWERS_PER_UPDATE, ARRIVED_DELAY_UPDATES, AnswerQueue, FIRST_BATCH_ANSWERS,
	FOUND_DELAY_UPDATES, PLAYER_FAILED_DELAY_UPDATES, ZOMBIE_FAILED_DELAY_UPDATES,
	lone_request_delay,
};
pub use request::{CornerFlags, CornerPoint, PathAnswer, PathRequest, PathStatus, Route};
pub use searcher::Searcher;
pub use tunables::{ActorPassage, DiagonalEdgeRule, LAST_RESORT_COST, Passage, Tunables};
pub use view::{Actor, EdgePiece, NavSquare, NavView, Obstacle, Stairs, VehicleHull};
pub use world_square::door_is_open_between;
pub use world_view::{NavCache, WorldNavView};
