//! Client executable; single player talks to an in-process server through the same interface as a remote one.
//!
//! First slice (roadmap 8.1 and the start of M1): a window that shows the world the renderer draws, with a free camera.
//! The world is built by `pz-world` through the render crates' opener; the in-process server and the player come with
//! steps 8.3 and 8.4.
//!
//! - [`options`]: the command line.
//! - [`scene`]: the thread that loads the world and draws the canvases the window shows parts of.
//! - [`timing`]: the timing log (`--timing`).
//! - [`zoom`]: the zoom factors of the original.
//! - [`view`]: the camera and what the keys, wheel and mouse do to it.
//! - [`world`]: the world the window shows, loaded around the camera and read through `WorldView`.
//! - [`views`]: the one place that names a renderer (`--renderer`).
//! - [`gpu`], [`display`]: the GPU for the window and the swapchain that shows the renderer's picture.
//! - [`audio`]: the sound backend chosen from the settings and `PZR_AUDIO`, fed every frame; [`credits`]: the credit lines.
//! - [`app`]: the main loop.

// wgpu's handle types are checked for `Send` through a long chain of types.
#![recursion_limit = "256"]

pub mod app;
pub mod audio;
pub mod credits;
pub mod display;
pub mod gpu;
pub mod options;
pub mod scene;
pub mod timing;
pub mod view;
pub mod views;
pub mod world;
pub mod zoom;
