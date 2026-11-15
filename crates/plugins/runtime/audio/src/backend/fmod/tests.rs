//! Tests of the loader and the Fmod backend over the fake function table: no library is opened and no sound can be made.

use std::path::PathBuf;
use std::sync::mpsc;

use super::commands::{Command, Shared, locked};
use super::engine::{Engine, Flow};
use super::fake::*;
use super::sys::OpenError;
use super::sys::trace::Tracer;
use super::*;
use crate::logic::pose::Pose;
use crate::logic::sound_backend::{BankReport, FmodOutput, Placement, StopMode};

fn started_engine() -> (Engine, Arc<Shared>) {
	let shared = Arc::new(Shared::default());
	let engine = Engine::start(fake_table(), FmodOutput::NoSoundNonRealTime, Arc::clone(&shared))
		.expect("the fake library starts");
	(engine, shared)
}

fn load_two_banks(engine: &mut Engine) -> BankReport {
	let (reply, answer) = mpsc::channel();
	let paths = vec![PathBuf::from("strings.bank"), PathBuf::from("main.bank")];
	assert_eq!(
		engine.handle(Command::LoadBanks {
			paths,
			reply
		}),
		Flow::Continue
	);
	answer.recv().expect("the engine answers a bank load")
}

fn play_click(
	engine: &mut Engine,
	shared: &Shared,
	id: u64,
) -> SoundId {
	let id = SoundId::from_raw(id);
	locked(&shared.playing).insert(id);
	engine.handle(Command::Play {
		id,
		event: "event:/UI/Click".to_owned(),
		placement: Placement::Screen,
		parameters: Vec::new(),
	});
	id
}

#[test]
fn the_output_is_set_before_the_studio_system_starts() {
	let _fake = serial();
	started_engine();
	let output = position_of("set_output 4").expect("the output is set");
	let initialise = position_of("initialize").expect("the system initialises");
	assert!(output < initialise);
}

#[test]
fn the_output_types_are_the_no_sound_ones_unless_a_device_is_asked_for() {
	for (output, expected) in
		[(FmodOutput::NoSound, "set_output 2"), (FmodOutput::NoSoundNonRealTime, "set_output 4")]
	{
		let _fake = serial();
		Engine::start(fake_table(), output, Arc::new(Shared::default())).expect("starts");
		assert!(position_of(expected).is_some(), "{output:?}");
	}
}

#[test]
fn a_device_request_sets_no_output_as_the_stock_does_not() {
	let _fake = serial();
	Engine::start(fake_table(), FmodOutput::Device, Arc::new(Shared::default())).expect("starts");
	assert!(position_of("set_output").is_none());
}

#[test]
fn the_start_up_follows_the_stocks_order_and_numbers() {
	let _fake = serial();
	started_engine();
	let create = position_of("studio_create").unwrap();
	let format = position_of("software_format 32000 6 0").expect("the software format is set");
	let initialise = position_of("initialize").unwrap();
	let settings = position_of("settings_3d 1 1 1").expect("the 3D settings are set");
	assert!(create < format && format < initialise && initialise < settings);
}

#[test]
fn a_library_of_another_line_or_an_older_patch_is_refused_and_released_again() {
	for version in [0x0002_0308, 0x0002_0400, 0x0002_0200, 0x0003_0300] {
		let _fake = serial();
		state().version = version;
		let result = Engine::start(fake_table(), FmodOutput::NoSound, Arc::new(Shared::default()));
		assert!(matches!(result, Err(OpenError::UnsupportedVersion(_))), "{version:#x}");
		assert!(position_of("initialize").is_none(), "{version:#x}");
		assert!(position_of("studio_release").is_some(), "{version:#x}");
	}
}

#[test]
fn a_no_sound_request_that_the_library_does_not_honour_is_refused() {
	let _fake = serial();
	state().ignore_output = true;
	let result =
		Engine::start(fake_table(), FmodOutput::NoSoundNonRealTime, Arc::new(Shared::default()));
	assert!(matches!(
		result,
		Err(OpenError::OutputNotHonoured {
			asked: 4,
			active: 1
		})
	));
}

#[test]
fn a_later_patch_of_the_pinned_line_is_accepted() {
	let _fake = serial();
	state().version = 0x0002_030C;
	let (engine, _) = started_engine();
	assert_eq!(engine.info(FmodOutput::NoSound).version, "2.03.0c");
}

#[test]
fn loading_banks_reads_the_events_buses_volume_handles_and_shared_parameters() {
	let _fake = serial();
	let (mut engine, shared) = started_engine();
	let report = load_two_banks(&mut engine);
	assert_eq!(report.loaded_count(), 2);
	let counts = report.counts;
	assert_eq!((counts.banks, counts.events, counts.pathless_events), (2, 3, 1));
	assert_eq!((counts.buses, counts.vcas, counts.strings, counts.global_parameters), (1, 1, 3, 1));
	let catalogue = locked(&shared.catalogue).clone();
	let click = catalogue.event("event:/UI/Click").expect("the click is listed");
	assert!(click.is_one_shot && !click.is_3d);
	assert_eq!(click.length_ms, 300);
	let ambience = catalogue.event("event:/World/Ambiance").expect("the ambience is listed");
	assert!(ambience.is_3d && !ambience.is_one_shot);
	assert_eq!(ambience.parameters.len(), 1);
	assert_eq!(ambience.parameters[0].name, "Wind");
	assert_eq!(ambience.parameters[0].default, 0.5);
	assert!(catalogue.global_parameters()[0].flags.is_global());
	assert_eq!(catalogue.bus_paths().collect::<Vec<_>>(), ["bus:/InGame"]);
	assert_eq!(catalogue.vca_paths().collect::<Vec<_>>(), ["vca:/Settings_Music"]);
}

#[test]
fn a_bank_that_fails_to_load_is_named_in_the_report() {
	let _fake = serial();
	let (mut engine, _) = started_engine();
	let (reply, answer) = mpsc::channel();
	let paths = vec![PathBuf::from("main.bank"), PathBuf::from("missing.bank")];
	engine.handle(Command::LoadBanks {
		paths,
		reply,
	});
	let report = answer.recv().unwrap();
	assert!(report.banks[0].error.is_none());
	assert!(report.banks[1].error.as_deref().unwrap().contains("studio_system_load_bank_file"));
}

/// Two small files standing for bank files, which a bank load can map.
fn two_bank_files(tag: &str) -> Vec<PathBuf> {
	let folder = std::env::temp_dir().join(format!("pz_audio_banks_{tag}_{}", std::process::id()));
	std::fs::create_dir_all(&folder).unwrap();
	["strings.bank", "main.bank"]
		.map(|name| {
			let path = folder.join(name);
			std::fs::write(&path, b"RIFF bank bytes").unwrap();
			path
		})
		.to_vec()
}

#[test]
fn a_bank_file_that_can_be_mapped_is_loaded_in_place_from_memory() {
	let _fake = serial();
	let (mut engine, _) = started_engine();
	let paths = two_bank_files("place");
	let (reply, answer) = mpsc::channel();
	engine.handle(Command::LoadBanks {
		paths: paths.clone(),
		reply,
	});
	let report = answer.recv().unwrap();
	std::fs::remove_dir_all(paths[0].parent().unwrap()).ok();
	assert!(report.banks.iter().all(|bank| bank.error.is_none()));
	assert_eq!(report.counts.events, 3, "the bank loaded from memory is read like any other");
	assert!(position_of("load_bank_memory 15 bytes, mode 1").is_some());
	assert!(position_of("load_bank ").is_none(), "no bank is read through the file load");
}

#[test]
fn a_bank_file_that_cannot_be_mapped_is_loaded_from_its_file() {
	let _fake = serial();
	let (mut engine, _) = started_engine();
	load_two_banks(&mut engine);
	assert!(position_of("load_bank strings.bank").is_some());
	assert!(position_of("load_bank_memory").is_none());
}

#[test]
fn a_bank_loaded_from_memory_is_named_by_its_file_in_the_trace() {
	let _fake = serial();
	let written = std::sync::Arc::new(std::sync::Mutex::new(Vec::<u8>::new()));
	let mut table = fake_table();
	table.attach_tracer(Tracer::to_writer(Box::new(SharedBuffer(written.clone())), 160));
	let mut engine =
		Engine::start(table, FmodOutput::NoSoundNonRealTime, Arc::new(Shared::default()))
			.expect("starts");
	let paths = two_bank_files("trace");
	let (reply, answer) = mpsc::channel();
	engine.handle(Command::LoadBanks {
		paths: paths.clone(),
		reply,
	});
	answer.recv().unwrap();
	engine.shutdown();
	std::fs::remove_dir_all(paths[0].parent().unwrap()).ok();
	let text = String::from_utf8(written.lock().unwrap().clone()).unwrap();
	let load = text
		.lines()
		.map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
		.find(|line| line["fn"] == "FMOD_Studio_System_LoadBankMemory")
		.expect("the load is traced");
	assert_eq!(load["name"], paths[0].to_string_lossy().as_ref());
	assert_eq!(load["a"][3], 1, "the in-place mode");
}

#[test]
fn playing_an_event_places_it_and_sets_its_parameters_before_it_starts_and_keeps_it_until_it_stops()
{
	let _fake = serial();
	let (mut engine, shared) = started_engine();
	let id = SoundId::from_raw(1);
	locked(&shared.playing).insert(id);
	let placement = Placement::World(Pose::at(5.0, 6.0, 1.0));
	engine.handle(Command::Play {
		id,
		event: "event:/World/Ambiance".to_owned(),
		placement,
		parameters: vec![("Wind".to_owned(), 0.25)],
	});
	let create = position_of("create_instance").unwrap();
	let pose = position_of("pose 0x3001 5 6 1").unwrap();
	let parameter = position_of("parameter 0x3001 Wind 0.25").unwrap();
	let start = position_of("start 0x3001").unwrap();
	assert!(create < pose && pose < parameter && parameter < start);
	assert!(
		position_of("release").is_none(),
		"an instance is released when it is seen stopped, not at the start"
	);
}

#[test]
fn an_event_no_bank_holds_is_counted_as_unknown_not_as_an_error() {
	let _fake = serial();
	let (mut engine, shared) = started_engine();
	let id = SoundId::from_raw(1);
	locked(&shared.playing).insert(id);
	engine.handle(Command::Play {
		id,
		event: "event:/Not/There".to_owned(),
		placement: Placement::Screen,
		parameters: Vec::new(),
	});
	assert_eq!(shared.unknown_events.load(Ordering::Relaxed), 1);
	assert_eq!(shared.command_errors.load(Ordering::Relaxed), 0);
	assert!(!locked(&shared.playing).contains(&id));
	assert!(position_of("start").is_none());
}

#[test]
fn a_sound_that_ended_is_dropped_from_the_playing_set_on_the_next_update() {
	let _fake = serial();
	let (mut engine, shared) = started_engine();
	let id = play_click(&mut engine, &shared, 1);
	engine.handle(Command::Update);
	assert!(locked(&shared.playing).contains(&id));
	finish_instance(0x3001);
	engine.handle(Command::Update);
	assert!(!locked(&shared.playing).contains(&id));
	assert_eq!(shared.updates.load(Ordering::Relaxed), 2);
	assert_eq!(calls().iter().filter(|call| call.starts_with("release 0x3001")).count(), 1);
	engine.handle(Command::Update);
	assert_eq!(
		calls().iter().filter(|call| call.starts_with("release 0x3001")).count(),
		1,
		"an instance is released once"
	);
}

#[test]
fn stopping_passes_the_mode_to_the_library_and_releases_in_the_same_frame() {
	let _fake = serial();
	let (mut engine, shared) = started_engine();
	let id = play_click(&mut engine, &shared, 1);
	engine.handle(Command::Stop {
		id,
		mode: StopMode::Immediate,
	});
	assert!(position_of("stop 0x3001 1").is_some());
	assert!(position_of("stop 0x3001 1").unwrap() < position_of("release 0x3001").unwrap());
	let id = play_click(&mut engine, &shared, 2);
	engine.handle(Command::Stop {
		id,
		mode: StopMode::Fade,
	});
	assert!(position_of("stop 0x3002 0").is_some());
}

#[test]
fn mix_and_shared_parameter_requests_reach_the_library_by_name() {
	let _fake = serial();
	let (mut engine, _) = started_engine();
	engine.handle(Command::SetGlobal {
		name: "WeatherWind".to_owned(),
		value: 0.75,
	});
	engine.handle(Command::SetVca {
		path: "vca:/Settings_Music".to_owned(),
		volume: 0.25,
	});
	engine.handle(Command::SetBusVolume {
		path: "bus:/InGame".to_owned(),
		volume: 0.5,
	});
	engine.handle(Command::SetMasterVolume {
		volume: 0.9,
	});
	engine.handle(Command::Pause {
		paused: true,
	});
	engine.handle(Command::SetListenerCount {
		count: 2,
	});
	engine.handle(Command::SetListener {
		index: 1,
		pose: Pose::at(7.0, 0.0, 0.0),
	});
	for expected in [
		"global_id WeatherWind 0.75",
		"vca_volume 0 0.25",
		"bus_volume 0x4000 0.5",
		"bus_volume 0x4001 0.9",
		"bus_paused 0x4001 1",
		"listeners 2",
		"listener 1 7",
	] {
		assert!(position_of(expected).is_some(), "{expected}");
	}
}

#[test]
fn a_vca_or_bus_the_banks_lack_is_a_counted_error_and_nothing_more() {
	let _fake = serial();
	let (mut engine, shared) = started_engine();
	engine.handle(Command::SetVca {
		path: "vca:/Nope".to_owned(),
		volume: 1.0,
	});
	assert_eq!(shared.command_errors.load(Ordering::Relaxed), 1);
	assert!(locked(&shared.last_error).as_deref().unwrap().contains("studio_system_get_vca"));
}

#[test]
fn a_loose_file_streams_on_a_named_group_and_is_released_when_it_ends() {
	let _fake = serial();
	let (mut engine, shared) = started_engine();
	let id = SoundId::from_raw(1);
	locked(&shared.playing).insert(id);
	engine.handle(Command::SetGroupVolume {
		group: "music".to_owned(),
		volume: 0.5,
	});
	engine.handle(Command::PlayStream {
		id,
		file: PathBuf::from("media/music/theme2.ogg"),
		group: "music".to_owned(),
		looped: true,
	});
	assert!(position_of("create_group music").is_some());
	assert!(position_of("create_stream media/music/theme2.ogg 0x8a").is_some());
	assert!(position_of("play_sound 0x7001").is_some());
	assert_eq!(calls().iter().filter(|call| call.starts_with("create_group")).count(), 1);
	engine.handle(Command::Update);
	assert!(locked(&shared.playing).contains(&id));
	finish_instance(0x8001);
	engine.handle(Command::Update);
	assert!(!locked(&shared.playing).contains(&id));
	assert!(position_of("sound_release 0x7001").is_some());
}

#[test]
fn the_backend_runs_on_its_own_thread_from_start_to_shutdown() {
	let _fake = serial();
	let mut backend = FmodBackend::start_with_table(fake_table(), FmodOutput::NoSoundNonRealTime)
		.expect("starts");
	let info = backend.info();
	assert_eq!(info.kind, BackendKind::Fmod);
	let fmod = info.fmod.expect("the library is described");
	assert_eq!((fmod.version.as_str(), fmod.build), ("2.03.09", 155273));
	let paths = [PathBuf::from("strings.bank"), PathBuf::from("main.bank")];
	let report = backend.load_banks(&paths);
	assert_eq!(report.counts.events, 3);
	assert!(backend.event_exists("event:/UI/Click"));
	assert!(!backend.event_exists("event:/Not/There"));
	assert_eq!(backend.event_info("event:/World/Ambiance").map(|e| e.is_3d), Some(true));
	let id = backend.play("event:/UI/Click", Placement::Screen, &[]);
	assert!(backend.is_playing(id));
	backend.update(FrameInfo {
		elapsed_ms: 16,
	});
	backend.stop(id, StopMode::Immediate);
	assert!(!backend.is_playing(id));
	backend.shutdown();
	assert!(!backend.is_playing(id));
	assert!(position_of("studio_release").is_some());
	let stats = backend.stats();
	assert_eq!((stats.dropped_commands, stats.command_errors, stats.unknown_events), (0, 0, 0));
	assert_eq!(stats.updates, 1);
}

#[test]
fn a_backend_whose_library_is_refused_does_not_start() {
	let _fake = serial();
	state().version = 0x0002_0400;
	let error =
		FmodBackend::start_with_table(fake_table(), FmodOutput::NoSound).err().expect("refused");
	assert!(error.message.contains("2.04.00"), "{error}");
}

#[test]
fn after_shutdown_every_call_is_ignored() {
	let _fake = serial();
	let mut backend =
		FmodBackend::start_with_table(fake_table(), FmodOutput::NoSound).expect("starts");
	backend.shutdown();
	assert!(backend.play("event:/UI/Click", Placement::Screen, &[]).is_none());
	backend.set_global("Season", 1.0);
	assert!(position_of("global").is_none());
}

#[test]
fn pose_updates_are_dropped_and_counted_when_the_audio_thread_falls_behind() {
	let _fake = serial();
	let mut backend =
		FmodBackend::start_with_table(fake_table(), FmodOutput::NoSound).expect("starts");
	let id = backend.play("event:/UI/Click", Placement::Screen, &[]);
	let stuck = UPDATE_GATE.lock().unwrap();
	backend.update(FrameInfo {
		elapsed_ms: 16,
	});
	let attempts = 3 * super::QUEUE_CAPACITY;
	for _ in 0..attempts {
		backend.set_pose(id, Pose::at(1.0, 1.0, 0.0));
	}
	let dropped = backend.stats().dropped_commands;
	drop(stuck);
	backend.shutdown();
	assert!(dropped > 0, "some updates were dropped");
	assert!(dropped < attempts as u64, "the queue took the first ones");
}

#[test]
fn the_music_starts_once_with_eight_parameters_at_zero_then_the_event_with_its_callback() {
	let _fake = serial();
	let (mut engine, _) = started_engine();
	engine.handle(Command::PrepareMix);
	engine.handle(Command::StartMusic);
	engine.handle(Command::StartMusic);
	let at_zero: Vec<String> =
		calls().into_iter().filter(|call| call.starts_with("global_id")).collect();
	let names: Vec<&str> = at_zero.iter().map(|call| call.split(' ').nth(1).unwrap()).collect();
	assert_eq!(names, crate::logic::music::MUSIC_PARAMETERS);
	assert!(at_zero.iter().all(|call| call.ends_with(" 0")));
	let voip =
		position_of("create_group VOIP").expect("the voice chat group is made with the music");
	let last_parameter = calls().iter().rposition(|call| call.starts_with("global_id")).unwrap();
	let callback = position_of("callback 0x3001 2050").expect("the callback mask is 2050");
	let start = position_of("start 0x3001").unwrap();
	assert!(voip < last_parameter && last_parameter < callback && callback < start);
	assert_eq!(calls().iter().filter(|call| call.starts_with("create_instance")).count(), 1);
	assert!(position_of("create_group InGameNonBank").is_some());
}

#[test]
fn the_music_instance_is_never_released_and_a_stopped_one_is_started_again() {
	let _fake = serial();
	let (mut engine, _) = started_engine();
	engine.handle(Command::StartMusic);
	engine.handle(Command::Update);
	assert!(position_of("release").is_none());
	finish_instance(0x3001);
	engine.handle(Command::Update);
	assert!(position_of("start 0x3002").is_some(), "found stopped, it is made and started again");
}

#[test]
fn pausing_the_game_pauses_the_in_game_bus_and_its_channel_group_only() {
	let _fake = serial();
	let (mut engine, _) = started_engine();
	engine.handle(Command::PrepareMix);
	engine.handle(Command::PauseGame {
		paused: true,
	});
	assert!(position_of("bus_paused 0x4000 1").is_some(), "the in-game bus");
	assert!(position_of("group_paused 0x6001 1").is_some(), "the group made at start");
	assert!(position_of("bus_paused 0x4001").is_none(), "not the master bus");
}

#[test]
fn a_call_trace_records_the_calls_with_names_handles_and_frames() {
	let _fake = serial();
	let written = std::sync::Arc::new(std::sync::Mutex::new(Vec::<u8>::new()));
	let mut table = fake_table();
	table.attach_tracer(Tracer::to_writer(Box::new(SharedBuffer(written.clone())), 160));
	let shared = Arc::new(Shared::default());
	let mut engine =
		Engine::start(table, FmodOutput::NoSoundNonRealTime, Arc::clone(&shared)).expect("starts");
	engine.handle(Command::SetVca {
		path: "vca:/Settings_Music".to_owned(),
		volume: 0.5,
	});
	let id = play_click(&mut engine, &shared, 1);
	engine.handle(Command::Update);
	engine.handle(Command::Stop {
		id,
		mode: StopMode::Fade,
	});
	engine.handle(Command::Mark {
		name: "click_start".to_owned(),
		unix_ms: 5,
		game_frame: 9,
	});
	engine.shutdown();
	let text = String::from_utf8(written.lock().unwrap().clone()).unwrap();
	let lines: Vec<serde_json::Value> =
		text.lines().map(|line| serde_json::from_str(line).expect("every line is JSON")).collect();
	assert_eq!(lines[0]["k"], "header");
	assert_eq!(lines[0]["format"], "pzr-audio-trace/1");
	assert_eq!(lines[0]["producer"], "pzr");
	let call = |function: &str| {
		lines.iter().find(|line| line["fn"] == function).unwrap_or_else(|| panic!("{function}"))
	};
	assert_eq!(
		call("FMOD_Studio_System_Initialize")["a"],
		serde_json::json!(["studio#1", 1024, 0, 0x20300, null])
	);
	assert_eq!(
		call("FMOD_System_SetSoftwareFormat")["a"],
		serde_json::json!(["sys#1", 32000, 6, 0])
	);
	let vca = call("FMOD_Studio_VCA_SetVolume");
	assert_eq!(
		(vca["name"].as_str(), vca["a"][1].as_f64()),
		(Some("vca:/Settings_Music"), Some(0.5))
	);
	let start = call("FMOD_Studio_EventInstance_Start");
	assert_eq!(start["name"], "event:/UI/Click");
	assert_eq!(start["fr"], 0);
	let stop = call("FMOD_Studio_EventInstance_Stop");
	assert_eq!(stop["a"], serde_json::json!(["inst#1", "ALLOWFADEOUT"]));
	assert_eq!(stop["fr"], 1, "one update finished before the stop");
	let mark = lines.iter().find(|line| line["k"] == "mark").expect("the mark");
	assert_eq!(
		(mark["name"].as_str(), mark["ms"].as_u64(), mark["gf"].as_u64()),
		(Some("click_start"), Some(5), Some(9))
	);
	assert_eq!(lines.last().unwrap()["k"], "end");
}

/// A writer the test can read after the tracer is dropped.
struct SharedBuffer(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for SharedBuffer {
	fn write(
		&mut self,
		bytes: &[u8],
	) -> std::io::Result<usize> {
		self.0.lock().unwrap().extend_from_slice(bytes);
		Ok(bytes.len())
	}

	fn flush(&mut self) -> std::io::Result<()> {
		Ok(())
	}
}
