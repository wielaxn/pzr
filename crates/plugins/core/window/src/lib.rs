//! The window plugin on SDL3, derived from the owner's window plugin (`window/core` and `window/backend_sdl3`) and the earlier platform code's
//! `pz-platform`: windows are entities, and the window library's events become raw input for the input plugin.
//!
//! - [`types`]: plain data: the typed [`InputEvent`]s, physical [`Key`]s and players, the
//!   [`WindowEvent`], [`WindowMode`] and [`WindowResolution`].
//! - [`logic`]: the conversions of library events ([`logic::convert`], [`logic::key_mapping`], [`logic::raw_events`]), the update
//!   clock ([`TickDriver`]), the library wrapper ([`logic::sdl_platform`]) and the two small unsafe wrappers.
//! - [`ecs`]: [`WindowPlugin`], the [`Window`] component, the resources and the five systems (pump, flush, create, update, cleanup).
//!
//! This is the only crate that talks to the window library.

pub mod ecs;
pub mod logic;
pub mod types;

pub use ecs::components::primary_window::PrimaryWindow;
pub use ecs::components::window::Window;
pub use ecs::components::window_handle::WindowHandle;
pub use ecs::plugin::WindowPlugin;
pub use ecs::resources::client_ticks::ClientTicks;
pub use ecs::resources::loop_control::LoopControl;
pub use ecs::resources::platform_queue::PlatformQueue;
pub use ecs::resources::pump_mode::ResourcePumpMode;
pub use ecs::resources::sdl_backend::SdlBackend;
pub use ecs::resources::window_events::WindowEvents;
pub use logic::sdl_platform::{PumpMode, QueuedEvent};
pub use logic::surface::WindowSurface;
pub use logic::tick::{FrameTicks, TickDriver};
pub use types::event::{
	GamepadAxis, GamepadButton, InputEvent, InputKind, KeyModifiers, MouseButton,
};
pub use types::keys::Key;
pub use types::platform_error::PlatformError;
pub use types::player::{ControllerId, LocalPlayerId};
pub use types::window_event::WindowEvent;
pub use types::window_mode::WindowMode;
pub use types::window_resolution::WindowResolution;
