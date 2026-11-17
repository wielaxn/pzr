//! The Lua sound surface through Lua, over the recording backend: what a script's calls ask the backend to do, and what
//! comes back to the script (spec/audio/lua-audio-api.md). Needs no game files: the sound scripts are made here.

use std::cell::RefCell;
use std::fs;
use std::rc::Rc;
use std::sync::Arc;

use pz_actors::headless::{CharacterHost, HostSetup};
use pz_audio::{
	EventCatalogue, EventInfo, Placement, Pose, RecordedCall, Recording, SoundClip, SoundId,
	SoundScript, SoundTable,
};
use pz_lua::{Lua, LuaOptions, Value};
use pz_lua_classes::SurfaceList;
use pz_lua_classes::sim_api::{CellLayout, OptionBook, SharedBackend, SimApi, SimInputs};
use pz_probe_kit::config::repo_root;

struct Fixture {
	lua: Lua,
	api: SimApi,
	backend: Rc<RefCell<Recording>>,
	log: Rc<RefCell<Vec<String>>>,
}

fn sound_table() -> SoundTable {
	let mut table = SoundTable::new();
	let mut click = SoundScript::new("UIClick");
	click.category = "UI".to_owned();
	click.is_3d = false;
	click.clips = vec![SoundClip::event("UI/Click")];
	table.insert(click);
	let mut door = SoundScript::new("DoorOpen");
	door.category = "Object".to_owned();
	door.clips = vec![SoundClip::event("Object/Door/Open"), SoundClip::event("Object/Door/Open2")];
	table.insert(door);
	for (name, event) in
		[("UIHighlightMainMenuItem", "UI/Highlight"), ("UIClickToStart", "UI/ClickToStart")]
	{
		let mut script = SoundScript::new(name);
		script.category = "UI".to_owned();
		script.clips = vec![SoundClip::event(event)];
		table.insert(script);
	}
	let mut engine = SoundScript::new("EngineLoop");
	engine.category = "Vehicle".to_owned();
	engine.looped = true;
	engine.master = pz_audio::SoundMaster::VehicleEngine;
	let mut clip = SoundClip::event("Vehicle/Engine");
	clip.distance_max = Some(60);
	engine.clips = vec![clip];
	table.insert(engine);
	table
}

fn fixture() -> Fixture {
	fixture_over(&SurfaceList::default())
}

fn fixture_over(surface: &SurfaceList) -> Fixture {
	let spec = |name: &str| {
		let path = repo_root().join("spec/data").join(name);
		fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
	};
	let options =
		OptionBook::from_tables(&spec("sandbox-options.tsv"), &spec("server-options.tsv"))
			.expect("the option tables parse");
	let world = Rc::new(RefCell::new(CharacterHost::new(1, HostSetup::default())));
	let inputs = SimInputs {
		options,
		professions: Vec::new(),
		cell: CellLayout {
			room_from: (0, 0),
			room_to: (0, 0),
		},
	};
	let api = SimApi::new(world, inputs);
	let catalogue = EventCatalogue::from_events([
		EventInfo::one_shot("event:/UI/Click", 400),
		EventInfo::one_shot("event:/Object/Door/Open", 900),
		EventInfo::one_shot("event:/Object/Door/Open2", 900),
		EventInfo::looping("event:/Vehicle/Engine"),
	]);
	let backend = Rc::new(RefCell::new(Recording::with_catalogue(Arc::new(catalogue))));
	let shared: SharedBackend = backend.clone();
	api.sound().set_backend(shared);
	api.sound().set_sound_table(sound_table());
	let lua = Lua::new(LuaOptions::default()).expect("the VM starts");
	let log = Rc::new(RefCell::new(Vec::new()));
	let sink = log.clone();
	lua.set_logger(move |entry| sink.borrow_mut().push(entry.message.clone()));
	api.install(&lua, surface).expect("the API installs");
	Fixture {
		lua,
		api,
		backend,
		log,
	}
}

impl Fixture {
	fn run(
		&self,
		source: &str,
	) -> Vec<Value> {
		self.lua.eval(source, "=sound").unwrap_or_else(|e| panic!("{e}"))
	}

	fn calls(&self) -> Vec<RecordedCall> {
		self.backend.borrow().calls().to_vec()
	}

	fn plays(&self) -> Vec<(SoundId, String, Placement)> {
		self.calls()
			.into_iter()
			.filter_map(|call| match call {
				RecordedCall::Play {
					id,
					event,
					placement,
					..
				} => Some((id, event, placement)),
				_ => None,
			})
			.collect()
	}
}

fn number(
	values: &[Value],
	at: usize,
) -> f64 {
	values[at].as_number().expect("a number")
}

#[test]
fn a_ui_sound_starts_an_event_on_the_screen_and_returns_its_id() {
	let f = fixture();
	let results = f.run(
		"local m = getSoundManager()
		 local id = m:playUISound('UIClick')
		 return id, m:isPlayingUISound(id), m:isPlayingUISound('UIClick')",
	);
	let plays = f.plays();
	assert_eq!(plays.len(), 1);
	assert_eq!(plays[0].1, "event:/UI/Click");
	assert_eq!(plays[0].2, Placement::Screen);
	assert_eq!(number(&results, 0), plays[0].0.raw() as f64);
	assert_eq!(results[1].as_bool(), Some(true));
	assert_eq!(results[2].as_bool(), Some(true));
}

#[test]
fn stopping_a_ui_sound_stops_it_and_it_is_no_longer_playing() {
	let f = fixture();
	let results = f.run(
		"local m = getSoundManager()
		 local id = m:playUISound('UIClick')
		 m:stopUISound(id)
		 return m:isPlayingUISound(id)",
	);
	assert_eq!(
		results[0].as_bool(),
		Some(true),
		"the stop is carried out by the emitter's next tick"
	);
	f.api.sound().tick_ui_emitter();
	assert_eq!(
		f.run("return getSoundManager():isPlayingUISound('UIClick')")[0].as_bool(),
		Some(true),
		"not in the frame of the call"
	);
	f.api.sound().tick_ui_emitter();
	assert_eq!(
		f.run("return getSoundManager():isPlayingUISound('UIClick')")[0].as_bool(),
		Some(false)
	);
	assert!(f.calls().iter().any(|call| matches!(call, RecordedCall::Stop { .. })));
}

#[test]
fn an_unknown_ui_sound_or_a_muted_interface_plays_nothing_and_returns_zero() {
	let f = fixture();
	let results = f.run(
		"local m = getSoundManager()
		 local unknown = m:playUISound('NoSuchSound')
		 m:setUiSoundMuted(true)
		 local muted = m:playUISound('UIClick')
		 return unknown, muted, m:isUiSoundMuted()",
	);
	assert_eq!(number(&results, 0), 0.0);
	assert_eq!(number(&results, 1), 0.0);
	assert_eq!(results[2].as_bool(), Some(true));
	assert!(f.plays().is_empty());
}

#[test]
fn the_ui_emitter_plays_the_same_sounds_as_the_manager() {
	let f = fixture();
	let results = f.run(
		"local e = getSoundManager():getUIEmitter()
		 local id = e:playSound('UIClick')
		 return e:isPlaying(id), e:isPlaying('UIClick'), e:isEmpty(), e:stopSoundByName('UIClick'), e:isEmpty()",
	);
	let flags: Vec<_> = results.iter().map(|v| v.as_bool()).collect();
	assert_eq!(flags[0..3], [Some(true), Some(true), Some(false)]);
	assert_eq!(number(&results, 3), 1.0);
	assert_eq!(flags[4], Some(true));
}

#[test]
fn a_character_emitter_plays_where_the_character_stands() {
	let f = fixture();
	f.run(
		"local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), 10, 20, 1)
		 p:getEmitter():playSound('DoorOpen')",
	);
	let plays = f.plays();
	assert_eq!(plays.len(), 1);
	assert_eq!(plays[0].2, Placement::World(Pose::at(10.0, 20.0, 1.0)));
}

#[test]
fn the_same_character_always_has_the_same_emitter_and_it_follows_the_character() {
	let f = fixture();
	let results = f.run(
		"local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), 10, 20, 0)
		 local e = p:getEmitter()
		 local id = e:playSound('EngineLoop')
		 p:setX(15)
		 e:playSound('DoorOpen')
		 return e == p:getEmitter(), tostring(e):find('CharacterSoundEmitter') ~= nil",
	);
	assert_eq!(results[0].as_bool(), Some(true));
	let first = f.plays()[0].0;
	assert_eq!(f.backend.borrow().silent().sound_pose(first), Some(Pose::at(15.0, 20.0, 0.0)));
}

#[test]
fn a_sound_played_at_a_given_place_is_there_and_the_emitter_stays_put() {
	let f = fixture();
	f.run(
		"local e = FMODSoundEmitter.new()
		 e:playSound('DoorOpen', 5, 6, 0)
		 e:playSound('DoorOpen')",
	);
	let plays = f.plays();
	assert_eq!(plays[0].2, Placement::World(Pose::at(5.0, 6.0, 0.0)));
	assert_eq!(plays[1].2, Placement::Screen);
}

#[test]
fn volume_pitch_and_parameters_reach_the_backend_only_for_the_emitters_own_sounds() {
	let f = fixture();
	let results = f.run(
		"local e = FMODSoundEmitter.new()
		 local id = e:playSound('EngineLoop')
		 e:setVolume(id, 0.5)
		 e:setPitch(id, 1.25)
		 e:setParameterValueByName(id, 'VehicleRPM', 900)
		 e:setVolume(999, 0.1)
		 e:setParameterValueByName(999, 'Other', 1)
		 return id, e:isUsingParameter(id, 'VehicleRPM'), e:isUsingParameter(id, 'Other')",
	);
	let id = SoundId::from_raw(number(&results, 0) as u64);
	let backend = f.backend.borrow();
	assert_eq!(backend.silent().sound_volume(id), Some(0.5));
	assert_eq!(backend.silent().sound_pitch(id), Some(1.25));
	assert_eq!(backend.silent().sound_parameter(id, "VehicleRPM"), Some(900.0));
	assert_eq!(results[1].as_bool(), Some(true));
	assert_eq!(results[2].as_bool(), Some(false));
	let touched_other = backend.calls().iter().any(|call| {
		matches!(call, RecordedCall::SetVolume { id, .. } | RecordedCall::SetParameter { id, .. } if id.raw() == 999)
	});
	assert!(!touched_other);
}

#[test]
fn stopping_by_id_by_name_and_all_reports_how_many_stopped() {
	let f = fixture();
	let results = f.run(
		"local e = FMODSoundEmitter.new()
		 local a = e:playSound('DoorOpen')
		 local b = e:playSound('DoorOpen')
		 local c = e:playSound('EngineLoop')
		 local one = e:stopSound(a)
		 local again = e:stopSound(a)
		 local named = e:stopSoundByName('DoorOpen')
		 e:stopAll()
		 return one, again, named, e:isEmpty(), e:isPlaying(c)",
	);
	assert_eq!(number(&results, 0), 1.0);
	assert_eq!(number(&results, 1), 0.0);
	assert_eq!(number(&results, 2), 1.0);
	assert_eq!(results[3].as_bool(), Some(true));
	assert_eq!(results[4].as_bool(), Some(false));
}

#[test]
fn a_sound_with_two_clips_plays_both_over_many_plays() {
	let f = fixture();
	f.run(
		"local e = FMODSoundEmitter.new()
		 for i = 1, 200 do e:playSound('DoorOpen') end",
	);
	let events: std::collections::BTreeSet<String> =
		f.plays().into_iter().map(|(_, event, _)| event).collect();
	assert_eq!(events.len(), 2);
}

#[test]
fn a_sound_at_a_square_plays_in_the_world_and_its_handle_stops_it() {
	let f = fixture();
	let results = f.run(
		"local square = getCell():getGridSquare(30, 40, 0)
		 local audio = getSoundManager():PlayWorldSound('DoorOpen', square, 10, 20, 1, false)
		 local before = audio:isPlaying()
		 audio:stop()
		 return before, audio:isPlaying(), tostring(audio):find('FMODAudio') ~= nil",
	);
	assert_eq!(f.plays()[0].2, Placement::World(Pose::at(30.0, 40.0, 0.0)));
	assert_eq!(results[0].as_bool(), Some(true));
	assert_eq!(results[1].as_bool(), Some(false));
}

#[test]
fn pausing_and_the_volumes_are_kept_and_reach_the_backend() {
	let f = fixture();
	let results = f.run(
		"local m = getSoundManager()
		 m:pauseSoundAndMusic()
		 pauseSoundAndMusic(true)
		 resumeSoundAndMusic()
		 m:setSoundVolume(0.25)
		 m:setMusicVolume(3)
		 m:setAmbientVolume(-1)
		 m:setVehicleEngineVolume(0.75)
		 return m:getSoundVolume(), m:getMusicVolume(), m:getAmbientVolume(), m:getVehicleEngineVolume()",
	);
	let pauses: Vec<bool> = f
		.calls()
		.iter()
		.filter_map(|call| match call {
			RecordedCall::PauseGameSound {
				paused,
			} => Some(*paused),
			_ => None,
		})
		.collect();
	assert_eq!(pauses, [true, true, false], "the game's sound is paused, not the whole mix");
	let volumes: Vec<f64> = (0..4).map(|i| number(&results, i)).collect();
	assert_eq!(volumes, [0.25, 1.0, 0.0, 0.75]);
}

#[test]
fn music_calls_keep_the_name_and_state_and_make_no_sound() {
	let f = fixture();
	let results = f.run(
		"local m = getSoundManager()
		 m:playMusic('Theme')
		 local playing = m:isPlayingMusic()
		 local name = m:getCurrentMusicName()
		 m:stopMusic('Theme')
		 return playing, name, m:IsMusicPlaying()",
	);
	assert_eq!(results[0].as_bool(), Some(true));
	assert_eq!(results[1].as_text().as_deref(), Some("Theme"));
	assert_eq!(results[2].as_bool(), Some(false));
	assert!(f.plays().is_empty());
}

#[test]
fn the_bank_keeps_voices_and_footsteps_and_the_dummy_bank_keeps_nothing() {
	let f = fixture();
	let results = f.run(
		"local bank = getFMODSoundBank()
		 bank:addVoice('MaleZombieIdle', 'ZombieIdleMale', 2)
		 bank:addFootstep('zombie_m', 'g', 'w', 'c', 'u')
		 local voice = bank:getVoice('MaleZombieIdle')
		 local steps = bank:getFootstep('zombie_m')
		 local dummy = getBaseSoundBank()
		 dummy:addVoice('X', 'Y', 1)
		 return voice.sound, voice.priority, steps.concrete, bank:getVoice('Nobody') == nil, dummy:getVoice('X') == nil",
	);
	assert_eq!(results[0].as_text().as_deref(), Some("ZombieIdleMale"));
	assert_eq!(number(&results, 1), 2.0);
	assert_eq!(results[2].as_text().as_deref(), Some("c"));
	assert_eq!(results[3].as_bool(), Some(true));
	assert_eq!(results[4].as_bool(), Some(true));
	assert_eq!(f.api.sound().voice("MaleZombieIdle").map(|v| v.priority), Some(2.0));
	assert_eq!(f.api.sound().footstep_count(), 1);
}

#[test]
fn the_bank_loader_is_the_lua_function_the_shipped_lua_defines_and_gets_the_bank() {
	let f = fixture();
	let before = f.api.run_sound_bank_loader(&f.lua).expect("no loader is fine");
	assert!(!before.ran);
	f.run(
		"function doLoadSoundbanks(bank)
		   for i = 1, 3 do bank:addVoice('Voice' .. i, 'Sound' .. i, i) end
		   getFMODSoundBank():addFootstep('human_m', 'a', 'b', 'c', 'd')
		 end",
	);
	let run = f.api.run_sound_bank_loader(&f.lua).expect("the loader runs");
	assert!(run.ran);
	assert_eq!((run.voices, run.footsteps), (3, 1));
	assert_eq!(f.api.sound().bank_load_count(), 1);
}

#[test]
fn sound_scripts_are_asked_by_name_category_and_loop() {
	let f = fixture();
	let results = f.run(
		"local sound = GameSounds.getSound('EngineLoop')
		 sound:setUserVolume(0.5)
		 local cats = GameSounds.getCategories()
		 return GameSounds.isKnownSound('DoorOpen'), GameSounds.isKnownSound('Nope'), sound:getName(), sound:getCategory(),
		   sound:getMasterName(), sound:isLooped(), sound:getUserVolume(), sound:getMaxDistanceOfClips(),
		   GameSounds.getSound('Nope') == nil, #cats, #GameSounds.getSoundsInCategory('Object')",
	);
	assert_eq!(results[0].as_bool(), Some(true));
	assert_eq!(results[1].as_bool(), Some(false));
	assert_eq!(results[2].as_text().as_deref(), Some("EngineLoop"));
	assert_eq!(results[3].as_text().as_deref(), Some("Vehicle"));
	assert_eq!(results[4].as_text().as_deref(), Some("VehicleEngine"));
	assert_eq!(results[5].as_bool(), Some(true));
	assert_eq!(number(&results, 6), 0.5);
	assert_eq!(number(&results, 7), 60.0);
	assert_eq!(results[8].as_bool(), Some(true));
	assert_eq!(number(&results, 9), 3.0);
	assert_eq!(number(&results, 10), 1.0);
}

#[test]
fn the_event_path_list_comes_from_the_loaded_banks() {
	let f = fixture();
	let results = f.run("local l = getFMODEventPathList() return #l, l[1]");
	assert_eq!(number(&results, 0), 4.0);
	assert_eq!(results[1].as_text().as_deref(), Some("event:/Object/Door/Open"));
}

#[test]
fn calls_with_unmeasured_shapes_are_accepted_and_do_nothing() {
	let f = fixture();
	f.run(
		"playServerSound('DoorOpen', 1, 2, 3)
		 sendPlaySound('DoorOpen', false)
		 stopSound(12)
		 local a = getAmbientStreamManager()
		 a:doGunEvent()
		 a:addAmbient('X', 1, 2, 3, 1.0)
		 return isSoundPlaying(1)",
	);
	assert!(f.plays().is_empty());
	assert!(f.log.borrow().is_empty(), "{:?}", f.log.borrow());
}

/// With the prepared API list installed, the hand-written sound classes sit over the placeholders and still work, and a
/// name this surface does not implement still reads "not implemented" instead of failing some other way.
#[test]
fn over_the_api_list_the_sound_classes_work_and_the_rest_stay_placeholders() {
	let path = repo_root().join(".local/lua-api/surface.txt");
	if !path.exists() {
		eprintln!("skipped: {} is not prepared", path.display());
		return;
	}
	let list = SurfaceList::read_file(&path).expect("the surface list reads");
	let f = fixture_over(&list);
	let results = f.run(
		"local m = getSoundManager()
		 local id = m:playUISound('UIClick')
		 local ok = m:isPlayingUISound(id)
		 m:StopSound(nil)
		 return ok",
	);
	assert_eq!(results[0].as_bool(), Some(true));
	assert!(
		f.log.borrow().iter().any(|m| m.contains("SoundManager.StopSound is not implemented")),
		"{:?}",
		f.log.borrow()
	);
	assert_eq!(f.plays().len(), 1);
}

// the interface audio of the first slice of the audio pass (spec/audio/ui.md)

/// The calls of the recording backend after the first `from` of them.
fn calls_since(
	f: &Fixture,
	from: usize,
) -> Vec<RecordedCall> {
	f.calls().split_off(from)
}

fn sets_of(calls: &[RecordedCall]) -> Vec<(String, f32)> {
	calls
		.iter()
		.filter_map(|call| match call {
			RecordedCall::SetGlobal {
				name,
				value,
			} => Some((name.clone(), *value)),
			RecordedCall::SetVca {
				path,
				volume,
			} => Some((path.clone(), *volume)),
			_ => None,
		})
		.collect()
}

#[test]
fn a_nil_or_empty_name_gives_zero_and_sends_nothing() {
	let f = fixture();
	let results = f.run(
		"local m = getSoundManager()
		 return m:playUISound(nil), m:playUISound('')",
	);
	assert_eq!((number(&results, 0), number(&results, 1)), (0.0, 0.0));
	assert!(f.calls().is_empty());
}

#[test]
fn two_ui_sounds_in_one_frame_start_two_instances_and_nothing_else_is_sent() {
	let f = fixture();
	f.run(
		"local m = getSoundManager()
		 m:playUISound('UIClick')
		 m:playUISound('UIClick')",
	);
	let calls = f.calls();
	assert_eq!(calls.len(), 2, "one play for each call and no parameter, volume or property");
	assert!(calls.iter().all(
		|call| matches!(call, RecordedCall::Play { parameters, .. } if parameters.is_empty())
	));
}

#[test]
fn stopping_a_playing_ui_sound_stops_it_with_the_fade_the_event_is_authored_with() {
	let f = fixture();
	f.run("local m = getSoundManager() m:stopUISound(m:playUISound('UIClick'))");
	assert!(
		!f.calls().iter().any(|call| matches!(call, RecordedCall::Stop { .. })),
		"not before the emitter's tick"
	);
	f.api.sound().tick_ui_emitter();
	assert!(
		!f.calls().iter().any(|call| matches!(call, RecordedCall::Stop { .. })),
		"not in the frame of the call"
	);
	f.api.sound().tick_ui_emitter();
	assert!(f.calls().iter().any(|call| matches!(
		call,
		RecordedCall::Stop {
			mode: pz_audio::StopMode::Fade,
			..
		}
	)));
}

#[test]
fn a_ui_sound_while_a_game_is_on_is_placed_at_the_listener_with_its_facing() {
	let f = fixture();
	let mut listener = Pose::at(10770.5, 10271.5, 0.0);
	listener.forward = pz_audio::Vec3::new(-std::f32::consts::FRAC_1_SQRT_2, -std::f32::consts::FRAC_1_SQRT_2, 0.0);
	listener.up = pz_audio::Vec3::new(0.0, 0.0, 1.0);
	f.api.sound().set_ui_listener(Some(listener));
	f.run("getSoundManager():playUISound('UIClick')");
	assert_eq!(f.plays()[0].2, Placement::World(listener));
	f.api.sound().set_ui_listener(None);
	f.run("getSoundManager():playUISound('UIClick')");
	assert_eq!(f.plays()[1].2, Placement::Screen);
}

#[test]
fn the_music_state_names_map_to_zero_through_four_and_a_value_is_sent_only_when_it_changes() {
	let f = fixture();
	f.run(
		"local m = getSoundManager()
		 m:setMusicState('MainMenu')
		 m:setMusicState('Loading')
		 m:setMusicState('Loading')
		 m:setMusicState('InGame')
		 m:setMusicState('PauseMenu')
		 m:setMusicState('Tutorial')
		 m:setMusicState('NoSuchState')",
	);
	let sent = sets_of(&f.calls());
	let state = |value: f32| ("MusicState".to_owned(), value);
	assert_eq!(
		sent,
		[state(1.0), state(2.0), state(3.0), state(4.0)],
		"MainMenu is the value the music started with"
	);
}

#[test]
fn pausing_the_sound_pauses_the_game_bus_and_sets_the_pause_music_state_and_resuming_reverses_it() {
	let f = fixture();
	f.run("local m = getSoundManager() m:setMusicState('InGame') m:pauseSoundAndMusic() m:resumeSoundAndMusic()");
	let calls = f.calls();
	let kinds: Vec<String> = calls
		.iter()
		.map(|call| match call {
			RecordedCall::SetGlobal {
				name,
				value,
			} => format!("{name} {value}"),
			RecordedCall::PauseGameSound {
				paused,
			} => format!("pause {paused}"),
			other => format!("{other:?}"),
		})
		.collect();
	assert_eq!(
		kinds,
		["MusicState 2", "pause true", "MusicState 3", "pause false", "MusicState 2"]
	);
}

#[test]
fn the_volume_option_setters_move_their_handles_at_once_every_time() {
	let f = fixture();
	f.run(
		"local core = getCore()
		 core:setOptionSoundVolume(7)
		 core:setOptionSoundVolume(7)
		 core:setOptionMusicVolume(3)
		 core:setOptionVehicleEngineVolume(0)
		 core:setOptionJumpScareVolume(4)
		 core:setOptionAmbientVolume(2)",
	);
	let vca = |path: &str, volume: f32| (path.to_owned(), volume);
	assert_eq!(
		sets_of(&f.calls()),
		[
			vca("vca:/Settings_Sfx", 0.7),
			vca("vca:/Settings_Sfx", 0.7),
			vca("vca:/Settings_Music", 0.3),
			vca("vca:/Settings_VehicleEngines", 0.0),
			vca("vca:/Settings_Ambience", 1.0),
		],
		"the jump-scare volume sends nothing and the ambient handle stays at full"
	);
}

#[test]
fn the_music_action_style_choice_sets_its_parameter_when_it_changes_and_the_library_sends_nothing()
{
	let f = fixture();
	f.run(
		"local core = getCore()
		 core:setOptionMusicActionStyle(1)
		 core:setOptionMusicActionStyle(2)
		 core:setOptionMusicActionStyle(2)
		 core:setOptionMusicLibrary(2)",
	);
	assert_eq!(sets_of(&f.calls()), [("MusicActionStyle".to_owned(), 1.0)]);
}

#[test]
fn an_interface_sound_the_engine_plays_goes_the_same_way_as_one_the_lua_plays() {
	let f = fixture();
	let id = f.api.play_engine_ui_sound("UIClickToStart");
	assert!(!id.is_none());
	assert_eq!(f.plays()[0].1, "event:/UI/ClickToStart");
	let before = f.calls().len();
	assert!(f.api.play_engine_ui_sound("NoSuchSound").is_none());
	assert!(calls_since(&f, before).is_empty());
}

#[test]
fn leaving_the_title_for_the_loading_screen_sets_the_music_state_and_puts_its_volume_back_to_the_option()
 {
	let f = fixture();
	f.api.sound().title_left_for_loading(7);
	f.api.sound().game_started();
	assert_eq!(
		sets_of(&f.calls()),
		[
			("MusicState".to_owned(), 1.0),
			("vca:/Settings_Music".to_owned(), 0.7),
			("MusicState".to_owned(), 2.0),
		]
	);
}
