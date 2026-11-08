//! Pathfinding: the route a character is given (spec `spec/sim/navigation.md`, ledger `sim.pathfinding.paths.001`).
//!
//! - [`logic`]: the pure rules: [`PathFinder`] (one pure query over a [`NavView`]), the
//!   [`AnswerQueue`] (when the answer is handed back: three updates after a lone request, the first eight of a burst together, then
//!   four per update), the tunables, [`WorldNavView`] and [`NavCache`] (the view over a real world), and [`arena`] (hand-built squares
//!   for tests and probes).
//! - [`collision`]: whether a character can step, hop or climb across the edge between two squares (spec `sim/movement-combat.md` W1 to W3,
//!   `sim/doors-windows.md`).
//! - [`types`]: plain data the plugin shares: [`PathAsk`], [`PathTicket`], [`PathAnswered`].
//! - [`ecs`]: [`NavPlugin`], the [`PathService`] resource, the [`PathRequests`] and [`PathTickets`] handoffs, and the three systems:
//!   `nav::accept_path_requests` and `nav::run_path_searches` (Zombies stage, in that order) and `nav::deliver_path_answers` (Nav stage).
//!
//! The design is in `docs/design/nav.md` and `docs/design/ecs.md` sections 9.2 and 12.9.

pub mod ecs;
pub mod logic;
pub mod types;

pub use ecs::handoffs::{PathRequests, PathTickets};
pub use ecs::plugin::NavPlugin;
pub use ecs::resources::path_service::PathService;
pub use ecs::resources::search_workers::SearchPolicy;
pub use logic::arena;
pub use logic::collision;
pub use logic::{
	ANSWERS_PER_UPDATE, ARRIVED_DELAY_UPDATES, Actor, ActorPassage, AnswerQueue, CornerFlags,
	CornerPoint, DiagonalEdgeRule, EdgePiece, FIRST_BATCH_ANSWERS, FOUND_DELAY_UPDATES,
	LAST_RESORT_COST, MAX_SEARCH_SIDE_SQUARES, NavCache, NavSquare, NavView, Obstacle,
	PLAYER_FAILED_DELAY_UPDATES, Passage, PathAnswer, PathFinder, PathRequest, PathStatus, Route,
	SEARCH_MARGIN_SQUARES, Searcher, Stairs, Tunables, VehicleHull, WorldNavView,
	ZOMBIE_FAILED_DELAY_UPDATES, door_is_open_between, lone_request_delay,
};
pub use types::path_ask::PathAsk;
pub use types::path_ticket::{PathAnswered, PathTicket};
