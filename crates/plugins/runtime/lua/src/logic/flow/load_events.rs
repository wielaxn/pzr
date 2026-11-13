//! The names of the events the loading screen's entry and the game screen's entry and update fire (spec/ui/boot-and-flow.md B13 to B17, B21, B22); the events
//! of the world build are named by its steps (`build/`).

/// The event the loading screen's entry fires on the main thread before the world is built (B13).
pub const EVENT_PRE_MAP_LOAD: &str = "OnPreMapLoad";

/// The interface is made inside the exit of the loading screen (B16): the event of the interface list.
pub const EVENT_CREATE_UI: &str = "OnCreateUI";

/// The two events that close the start of a game, back to back in this order (B17).
pub const EVENT_GAME_START: &str = "OnGameStart";
pub const EVENT_LOAD: &str = "OnLoad";

/// The events of the game screen's update and draw (B21, B22).
pub const EVENT_TICK_EVEN_PAUSED: &str = "OnTickEvenPaused";
pub const EVENT_TICK: &str = "OnTick";
pub const EVENT_POST_RENDER: &str = "OnPostRender";
