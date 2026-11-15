//! The renderer's window half: everything between the renderer's pictures and a window on the screen.
//!
//! - [`logic`]: the options of a window run, the renderer choice's rules, the timing log and the run summary.
//! - [`ecs`]: the presentation plugin and its nine systems (ask the scene thread, take its messages, compose, present), the scene thread's
//!   app (`SceneStage`), and the resources they share.
//! - [`scene_thread`], [`scene_state`], [`client_world`]: the thread that builds the world and draws the canvases, what the window knows
//!   of it, and the world it builds from the install.
//! - [`display`], [`window_gpu`]: the swapchain and the blit that puts the picture on it, and the GPU opened for a window's surface.
//! - [`renderer_choice`]: the one place that names a renderer.
//! - [`menu_window`]: the window of the normal start, which shows the interface (the draw list of the shipped interface Lua, painted by `pz-render-ui`).
//! - [`run`]: the frame runner: builds the frame app, opens the window, runs the loop, and calls a [`play::Play`] once a frame.

// wgpu's handle types are checked for `Send` through a long chain of types.
#![recursion_limit = "256"]

pub mod canvas_guard;
pub mod client_world;
pub mod display;
pub mod ecs;
pub mod logic;
pub mod menu_input;
pub mod menu_window;
pub mod play;
pub mod preview_renderer;
pub mod renderer_choice;
pub mod run;
pub mod scene_state;
pub mod scene_thread;
pub mod window_gpu;
pub mod world_layer;
