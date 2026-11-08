//! The Lua sound classes and the audio plugin share one backend: a sound Lua starts is the backend's, a request Rust posts to the
//! audio plugin reaches the same backend, and the id Lua got back at once is valid there.

use std::sync::Arc;

use pz_audio::{
	AudioMode, AudioPlugin, AudioReport, BackendKind, EventCatalogue, EventInfo, Placement, Pose,
	Recording, SoundBackend, SoundRequest, SoundRequests, StopMode,
};
use pz_entities::{App, Runner};
use pz_lua_api::SharedSoundBackend;
use pz_stages::SimStage;

const ENGINE: &str = "event:/Vehicle/Engine";

fn report() -> AudioReport {
	AudioReport {
		asked: AudioMode::Off,
		backend: BackendKind::Recording,
		notes: Vec::new(),
		banks_loaded: 0,
		events: 0,
	}
}

fn shared_backend() -> SharedSoundBackend {
	let catalogue = EventCatalogue::from_events([EventInfo::looping(ENGINE)]);
	SharedSoundBackend::new(Box::new(Recording::with_catalogue(Arc::new(catalogue))))
}

fn audio_runner(shared: &SharedSoundBackend) -> Runner {
	let mut app = App::new(&SimStage::ALL);
	app.resources.insert(shared.audio_device(report()));
	app.add_plugin(AudioPlugin);
	app.finish().expect("the audio plugin plans")
}

#[test]
fn a_sound_started_by_one_holder_is_playing_for_the_other() {
	let shared = shared_backend();
	let mut lua_side = shared.clone();
	let id = lua_side.play(ENGINE, Placement::World(Pose::at(1.0, 2.0, 0.0)), &[]);
	assert!(shared.is_playing(id));
	lua_side.stop(id, StopMode::Immediate);
	assert!(!shared.is_playing(id));
}

#[test]
fn a_request_posted_to_the_audio_plugin_stops_the_sound_lua_started() {
	let shared = shared_backend();
	let mut runner = audio_runner(&shared);
	let mut lua_side = shared.clone();
	let id = lua_side.play(ENGINE, Placement::Screen, &[]);
	assert!(shared.is_playing(id));

	let mut mailbox = runner.resources.write::<SoundRequests>().expect("the mailbox");
	mailbox.post(SoundRequest::Stop {
		id,
		mode: StopMode::Immediate,
	});
	drop(mailbox);
	runner.tick();

	assert!(!shared.is_playing(id));
}
