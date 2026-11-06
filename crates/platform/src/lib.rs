//! Window, input, gamepad. (The sound backends live in `pz-audio`; the audio device of the fallback mixer will come back
//! here, docs/design/audio.md, task A10.)
//!
//! This crate is the only place that talks to the window library (SDL3). Everything it hands out is plain data of
//! our own: typed input events, a window size, a tick plan, so the rest of the client does not know which library
//! sits underneath, and a later port to another platform replaces this crate only (docs/plans/platforms.md).
//!
//! - [`player`]: [`LocalPlayerId`] and [`ControllerId`]; every input event names the local player it is for.
//! - [`keys`]: the keyboard keys, as physical keys with their scancode.
//! - [`event`]: [`InputEvent`], the typed events of keyboard, mouse, text, window and gamepads.
//! - [`convert`]: library events to ours. A pure function, tested without a window.
//! - [`window`]: [`Platform`] (start-up and the event pump), [`Window`] and the surface handles for the renderer.
//! - [`tick`]: [`TickDriver`], the fixed-rate update clock of the client (60 per second).

pub mod convert;
pub mod event;
pub mod keys;
pub mod player;
pub mod tick;
pub mod window;

pub use event::{GamepadAxis, GamepadButton, InputEvent, InputKind, KeyModifiers, MouseButton};
pub use keys::Key;
pub use player::{ControllerId, LocalPlayerId};
pub use tick::{FrameTicks, TickDriver};
pub use window::{Platform, PlatformError, Window, WindowOptions, WindowSurface};
