//! The Audio stage on the scheduler: the simulation posts, the stage plays, in the order the client makes the calls.

mod support;

use pz_actors::placement::Position;
use pz_audio::{
	AudioDevice, AudioMode, AudioPlugin, AudioReport, BackendKind, LocalListener, LocalPlayerId,
	MixChange, MixChanges, Placement, Pose, RecordedCall, SoundId, SoundRequest, SoundRequests,
	StopMode,
};
use pz_entities::{App, Runner};
use pz_stages::SimStage;
use support::watched_recording::WatchedRecording;

const CLICK: &str = "event:/UI/Click";

fn app_on(recording: &WatchedRecording) -> App {
	let mut app = App::new(&SimStage::ALL);
	let report = AudioReport {
		asked: AudioMode::Off,
		backend: BackendKind::Recording,
		notes: Vec::new(),
		banks_loaded: 0,
		events: 0,
	};
	app.resources.insert(AudioDevice::from_backend(Box::new(recording.clone()), report));
	app.add_plugin(AudioPlugin);
	app
}

fn runner_on(recording: &WatchedRecording) -> Runner {
	app_on(recording).finish().expect("the audio plugin plans")
}

fn post(
	runner: &Runner,
	request: SoundRequest,
) {
	runner.resources.write::<SoundRequests>().expect("mailbox").post(request);
}

fn post_mix(
	runner: &Runner,
	change: MixChange,
) {
	runner.resources.write::<MixChanges>().expect("mailbox").post(change);
}

fn play_click() -> SoundRequest {
	SoundRequest::Play {
		event: CLICK.into(),
		placement: Placement::Screen,
		parameters: vec![("Volume".into(), 0.5)],
	}
}

#[test]
fn a_tick_with_nothing_posted_only_steps_the_backend() {
	let recording = WatchedRecording::new();
	let mut runner = runner_on(&recording);
	runner.tick();
	assert_eq!(
		recording.calls(),
		vec![RecordedCall::Update {
			elapsed_ms: 17
		}]
	);
}

#[test]
fn posted_requests_are_played_in_the_order_they_were_posted() {
	let recording = WatchedRecording::new();
	let mut runner = runner_on(&recording);
	post(&runner, play_click());
	post(
		&runner,
		SoundRequest::Stop {
			id: SoundId::from_raw(1),
			mode: StopMode::Fade,
		},
	);
	runner.tick();
	let calls = recording.calls();
	assert_eq!(
		calls[0],
		RecordedCall::Play {
			id: SoundId::from_raw(1),
			event: CLICK.to_owned(),
			placement: Placement::Screen,
			parameters: vec![("Volume".to_owned(), 0.5)],
		}
	);
	assert_eq!(
		calls[1],
		RecordedCall::Stop {
			id: SoundId::from_raw(1),
			mode: StopMode::Fade
		}
	);
	assert_eq!(runner.resources.read::<SoundRequests>().unwrap().len(), 0);
}

#[test]
fn mix_changes_come_before_sounds_and_the_listener_before_the_backend_step() {
	let recording = WatchedRecording::new();
	let mut app = app_on(&recording);
	let player = app.world.spawn((
		LocalListener(LocalPlayerId::FIRST),
		Position {
			x: 10.5,
			y: 20.5,
			level: 1,
		},
	));
	let mut runner = app.finish().expect("plans");
	post(&runner, play_click());
	post_mix(
		&runner,
		MixChange::SetGlobal {
			name: "RainIntensity".into(),
			value: 0.25,
		},
	);
	runner.tick();
	let calls = recording.calls();
	assert_eq!(calls.len(), 4);
	assert_eq!(
		calls[0],
		RecordedCall::SetGlobal {
			name: "RainIntensity".into(),
			value: 0.25
		}
	);
	assert!(matches!(calls[1], RecordedCall::Play { .. }));
	assert_eq!(
		calls[2],
		RecordedCall::SetListener {
			player: LocalPlayerId::FIRST,
			pose: Pose::at(10.5, 20.5, 1.0)
		}
	);
	assert_eq!(
		calls[3],
		RecordedCall::Update {
			elapsed_ms: 17
		}
	);
	assert!(runner.world.contains(player));
}

#[test]
fn a_listener_follows_its_character() {
	let recording = WatchedRecording::new();
	let mut app = app_on(&recording);
	let player = app.world.spawn((
		LocalListener(LocalPlayerId::FIRST),
		Position {
			x: 1.0,
			y: 2.0,
			level: 0,
		},
	));
	let mut runner = app.finish().expect("plans");
	runner.tick();
	runner.world.query_one_mut::<&mut Position>(player).unwrap().x = 5.0;
	runner.tick();
	let listeners: Vec<Pose> = recording
		.calls()
		.into_iter()
		.filter_map(|call| match call {
			RecordedCall::SetListener {
				pose,
				..
			} => Some(pose),
			_ => None,
		})
		.collect();
	assert_eq!(listeners, vec![Pose::at(1.0, 2.0, 0.0), Pose::at(5.0, 2.0, 0.0)]);
}

#[test]
fn losing_focus_pauses_once() {
	let recording = WatchedRecording::new();
	let mut runner = runner_on(&recording);
	post_mix(&runner, MixChange::PauseForFocus(true));
	post_mix(&runner, MixChange::PauseForFocus(true));
	runner.tick();
	let pauses = recording
		.calls()
		.into_iter()
		.filter(|call| matches!(call, RecordedCall::Pause { .. }))
		.count();
	assert_eq!(pauses, 1);
}

#[test]
fn a_plugin_without_a_host_device_runs_silent() {
	let mut app = App::new(&SimStage::ALL);
	app.add_plugin(AudioPlugin);
	let mut runner = app.finish().expect("plans");
	post(&runner, play_click());
	runner.tick();
	let device = runner.resources.read::<AudioDevice>().unwrap();
	assert_eq!(device.report().backend, BackendKind::Silent);
}

/// An `options.ini` with volumes reaches the mix through the stage: the posted changes become one `set_vca` call per handle, with the
/// option over ten (the ambience stays full).
#[test]
fn the_volumes_of_an_options_file_reach_the_backend_as_the_spec_says() {
	use pz_audio::UserVolumes;
	use pz_options::{OptionFiles, OptionOverrides, load_options};
	let folder = std::env::temp_dir().join(format!("pz-audio-volumes-{}", std::process::id()));
	std::fs::create_dir_all(&folder).expect("a scratch folder");
	let file = folder.join("options.ini");
	std::fs::write(
		&file,
		"VERSION=1\nsoundVolume=6\nmusicVolume=2\nambientVolume=0\nvehicleEngineVolume=10\n",
	)
	.expect("the options file");
	let files = OptionFiles::NONE.with_client_file(file);
	let loaded = load_options(&files, &OptionOverrides::default()).expect("options");
	let sound = pz_options::SoundOptions::from_options(loaded.client.options());
	let recording = WatchedRecording::new();
	let mut runner = runner_on(&recording);
	for change in UserVolumes::from_sound_options(&sound).mix_changes() {
		post_mix(&runner, change);
	}
	runner.tick();
	let vcas: Vec<(String, f32)> = recording
		.calls()
		.into_iter()
		.filter_map(|call| match call {
			RecordedCall::SetVca {
				path,
				volume,
			} => Some((path, volume)),
			_ => None,
		})
		.collect();
	assert_eq!(
		vcas,
		[
			("vca:/Settings_Sfx".to_owned(), 0.6),
			("vca:/Settings_Music".to_owned(), 0.2),
			("vca:/Settings_Ambience".to_owned(), 1.0),
			("vca:/Settings_VehicleEngines".to_owned(), 1.0),
		]
	);
	let _ = std::fs::remove_dir_all(&folder);
}
