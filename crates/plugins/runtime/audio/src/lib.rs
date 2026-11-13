//! Played audio: the sound backend trait and the backends behind it, the sound script table, the emitter model, and
//! the loader for the user's installed FMOD, with the Audio stage that plays the simulation's sound requests. Design:
//! `docs/design/audio.md`; specs: `spec/audio/`.
//!
//! The simulation never waits on audio and audio never writes simulation state: sounds are posted as data
//! ([`SoundRequests`], [`MixChanges`]) and the Audio stage, last in the tick, turns them into calls on the backend. Silence is the
//! default: [`AudioDevice::silent`] is what tests, tools and the dedicated server use, and [`open_backend`] starts the real FMOD
//! only when the settings and the `PZR_AUDIO` variable ask for it.
//!
//! - [`logic`]: [`SoundBackend`], the one trait, and the plain data that goes through it; [`SoundId`] and [`Pose`]; what the loaded
//!   banks hold ([`EventCatalogue`]); the sound script table and the Lua-visible emitter model; where the banks are.
//! - [`backend`]: the backends (the silent one, the one that logs its calls, the FMOD loader and its audio thread, which holds the
//!   only `unsafe` code) and `audio.mode`, `PZR_AUDIO` and [`open_backend`].
//! - [`types`]: the requests the simulation posts.
//! - [`ecs`]: [`AudioPlugin`], the [`AudioDevice`] and the mailboxes as resources, the [`LocalListener`] marker, and the four systems.

pub mod backend;
pub mod ecs;
pub mod logic;
pub mod types;

pub use backend::choice::{AudioChoice, audio_choice, audio_variable};
pub use backend::fmod::{FmodBackend, FmodSettings, FmodStartError, FmodStats};
pub use backend::mode::{AudioMode, AudioSettings, OpenedBackend, open_backend, resolve_mode};
pub use backend::recording::{RecordedCall, Recording};
pub use backend::silent::Silent;
pub use ecs::components::local_listener::LocalListener;
pub use ecs::plugin::AudioPlugin;
pub use ecs::resources::audio_device::{AudioDevice, AudioReport};
pub use ecs::resources::sound_requests::{MixChanges, SoundRequests};
pub use ecs::resources::user_volumes::{
	AMBIENCE_VCA, EFFECTS_VCA, MUSIC_VCA, OPTION_VOLUME_STEPS, UserVolumes, VEHICLE_ENGINES_VCA,
};
pub use ecs::startup::{start_audio, start_audio_parts, update_audio};
pub use logic::banks::{BANK_FILES, GAME_BANK_FILES, bank_paths, game_bank_paths, natives_folder};
pub use logic::catalogue::{CatalogueCounts, EventCatalogue, EventInfo, ParameterInfo};
pub use logic::credits::{FMOD_CREDIT, credit_lines};
pub use logic::emitter::{Emitter, EmitterOwner};
pub use logic::ids::{SoundId, SoundIds};
pub use logic::music::{
	LIGHTNING_MARKER, MUSIC_ACTION_STYLE_PARAMETER, MUSIC_EVENT, MUSIC_PARAMETERS,
	MUSIC_STATE_PARAMETER, MusicMarker, MusicParameters, MusicState, action_style_value,
};
pub use logic::pose::{Pose, Vec3};
pub use logic::sound_backend::{
	BackendInfo, BackendKind, BankLoad, BankReport, FmodInfo, FmodOutput, FrameInfo, Placement,
	SoundBackend, StopMode,
};
pub use logic::sound_table::{SoundClip, SoundMaster, SoundScript, SoundTable};
pub use logic::ui_sounds::{CLICK_TO_START_SOUND, ENGINE_BUTTON_SOUND};
pub use pz_core::LocalPlayerId;
pub use types::mix_change::MixChange;
pub use types::sound_request::SoundRequest;
