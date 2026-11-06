//! Pathfinding: the route a character is given (spec `spec/sim/navigation.md`, ledger `sim.pathfinding.paths.001`).
//!
//! - [`PathFinder`]: one pure query. Give it a [`NavView`] (the read-only view of squares), a [`PathRequest`] (who, from
//!   which square, to which square) and a [`Route`] buffer; it answers [`PathStatus::Found`] with the corner points and the
//!   length, [`PathStatus::Failed`] or [`PathStatus::Arrived`]. The same input always gives the same output.
//! - [`NavView`], [`NavSquare`], [`Obstacle`], [`EdgePiece`], [`Stairs`]: what the finder reads of the world.
//! - [`Tunables`]: the costs and blocks of each kind of piece, as data.
//! - [`AnswerQueue`]: when the answer is handed back (three updates later; the first 8 requests together, then 4 per update).
//!   The simulation owns the delay; the finder itself answers at once.
//! - [`NavCache`] and [`WorldNavView`]: the view over the real world, with what it works out kept per chunk revision.
//! - [`arena`]: hand-built squares for tests and probes.
//!
//! The design is in `docs/design/nav.md`.

pub mod arena;
mod clearance;
mod finder;
mod hull;
mod queue;
mod request;
mod route;
mod search;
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
pub use tunables::{ActorPassage, DiagonalEdgeRule, LAST_RESORT_COST, Passage, Tunables};
pub use view::{Actor, EdgePiece, NavSquare, NavView, Obstacle, Stairs, VehicleHull};
pub use world_square::door_is_open_between;
pub use world_view::{NavCache, WorldNavView};
