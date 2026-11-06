//! Played audio: the sound backend trait and the backends behind it, the sound script table, the emitter model and the
//! loader for the user's installed FMOD. Design: `docs/design/audio.md`; specs: `spec/audio/`.
//!
//! This crate depends on `pz-core` only and knows no window library. The sim never waits on it and it never writes sim state.
//! Silence is the default: [`Silent`] is what tests, tools and the dedicated server use, and [`open_backend`] starts the real
//! FMOD only when the settings and the `PZR_AUDIO` variable ask for it.
//!
//! - [`backend`]: [`SoundBackend`], the one trait, and the plain data that goes through it.
//! - [`banks`]: where the bank files and the FMOD libraries are inside an install.
//! - [`ids`], [`pose`]: [`SoundId`] and where things are.
//! - [`catalogue`]: what the loaded banks hold (events and their facts, buses, volume handles, shared parameters).
//! - [`silent`], [`recording`]: the backends that make no sound; the second logs its calls.
//! - [`sound_table`], [`emitter`]: the sound scripts' view and the Lua-visible emitter model.
//! - [`fmod`]: the `Fmod` backend (the loader and the audio thread; the only `unsafe` code).
//! - [`mode`]: `audio.mode`, `PZR_AUDIO` and [`open_backend`].

pub mod backend;
pub mod banks;
pub mod catalogue;
pub mod emitter;
pub mod fmod;
pub mod ids;
pub mod mode;
pub mod pose;
pub mod recording;
pub mod silent;
pub mod sound_table;

pub use backend::{
	BackendInfo, BackendKind, BankLoad, BankReport, FmodInfo, FmodOutput, FrameInfo, Placement,
	SoundBackend, StopMode,
};
pub use banks::{BANK_FILES, bank_paths, natives_folder};
pub use catalogue::{CatalogueCounts, EventCatalogue, EventInfo, ParameterInfo};
pub use emitter::{Emitter, EmitterOwner};
pub use fmod::{FmodBackend, FmodSettings, FmodStartError, FmodStats};
pub use ids::{SoundId, SoundIds};
pub use mode::{AudioMode, AudioSettings, OpenedBackend, open_backend, resolve_mode};
pub use pose::{Pose, Vec3};
pub use pz_core::LocalPlayerId;
pub use recording::{RecordedCall, Recording};
pub use silent::Silent;
pub use sound_table::{SoundClip, SoundMaster, SoundScript, SoundTable};
