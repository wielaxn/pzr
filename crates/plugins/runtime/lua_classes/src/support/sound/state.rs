//! What the Lua sound surface keeps between calls: the backend it plays through, the sound scripts, the emitters, the
//! voice and footstep tables, and the mix numbers a script can read back.
//!
//! The backend is a trait object, so the same classes run over the silent backend, a recording one in tests, or the
//! client's real one. Calls borrow one thing at a time and never call back into Lua, except [`SoundHost::run_sound_bank_loader`]
//! which holds no borrow while Lua runs.

use std::cell::{Cell, Ref, RefCell, RefMut};
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use pz_audio::{
	AMBIENCE_VCA, EFFECTS_VCA, Emitter, EmitterOwner, MUSIC_ACTION_STYLE_PARAMETER,
	MUSIC_STATE_PARAMETER, MUSIC_VCA, MusicMarker, MusicParameters, MusicState,
	OPTION_VOLUME_STEPS, Pose, Silent, SoundBackend, SoundId, SoundTable, StopMode,
	VEHICLE_ENGINES_VCA, Vec3, action_style_value,
};

use crate::support::target::Target;

/// The backend as the Lua side shares it with the program that owns the audio.
pub type SharedBackend = Rc<RefCell<dyn SoundBackend>>;

/// The slot of the emitter that belongs to the interface (`getUIEmitter`).
pub const UI_EMITTER: u32 = 0;
/// The slot of the emitter for sounds at a place that belongs to no object (`PlayWorldSound`).
pub const WORLD_EMITTER: u32 = 1;

/// The volume every sound group has until a script or the options set it.
const FULL_VOLUME: f32 = 1.0;

/// Which Lua class an emitter shows as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmitterClass {
	/// The emitter of the interface or of an object.
	Plain,
	/// The emitter of a character (adds footsteps and voices).
	Character,
}

/// One emitter and what Lua can ask about its sounds.
pub struct EmitterSlot {
	pub emitter: Emitter,
	pub class: EmitterClass,
	/// The thing the emitter follows; none for the interface.
	pub owner: Option<Target>,
	/// The parameter names a script set on each sound, for `isUsingParameter`.
	pub parameters: HashMap<SoundId, Vec<String>>,
}

/// A voice of the bank: a sound script and how much it matters when many compete.
#[derive(Clone, Debug, PartialEq)]
pub struct Voice {
	pub alias: String,
	pub sound: String,
	pub priority: f32,
}

/// The sound scripts one kind of character plays on each ground.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FootstepSet {
	pub alias: String,
	pub grass: String,
	pub wood: String,
	pub concrete: String,
	pub upstairs: String,
}

/// The volumes the options screen reads and writes, and the music a script asked for.
#[derive(Clone, Debug, PartialEq)]
pub struct Mix {
	pub sound_volume: f32,
	pub music_volume: f32,
	pub ambient_volume: f32,
	pub vehicle_engine_volume: f32,
	pub ui_muted: bool,
	/// The music name `playMusic` was last given, while it is "playing".
	pub music_playing: Option<String>,
	/// The state name `setMusicState` was last given.
	pub music_state: String,
}

impl Default for Mix {
	fn default() -> Mix {
		Mix {
			sound_volume: FULL_VOLUME,
			music_volume: FULL_VOLUME,
			ambient_volume: FULL_VOLUME,
			vehicle_engine_volume: FULL_VOLUME,
			ui_muted: false,
			music_playing: None,
			music_state: String::new(),
		}
	}
}

/// The sound state of one Lua host.
pub struct SoundHost {
	backend: RefCell<SharedBackend>,
	table: RefCell<SoundTable>,
	emitters: RefCell<Vec<EmitterSlot>>,
	voices: RefCell<BTreeMap<String, Voice>>,
	footsteps: RefCell<BTreeMap<String, FootstepSet>>,
	mix: RefCell<Mix>,
	user_volumes: RefCell<HashMap<String, f32>>,
	game_sound_names: RefCell<Vec<String>>,
	preview: Cell<SoundId>,
	bank_loads: Cell<u32>,
	music: RefCell<MusicParameters>,
	ui_listener: Cell<Option<Pose>>,
	pending_ui_stops: RefCell<Vec<SoundId>>,
	staged_ui_stops: RefCell<Vec<SoundId>>,
}

impl SoundHost {
	/// A sound host over the silent backend and an empty sound table: nothing plays, every call succeeds.
	pub fn silent() -> SoundHost {
		SoundHost::over(Rc::new(RefCell::new(Silent::default())))
	}

	/// A sound host over a backend.
	pub fn over(backend: SharedBackend) -> SoundHost {
		let ui = EmitterSlot::new(EmitterOwner::Ui, EmitterClass::Plain, None);
		let world = EmitterSlot::new(EmitterOwner::World, EmitterClass::Plain, None);
		SoundHost {
			backend: RefCell::new(backend),
			table: RefCell::new(SoundTable::new()),
			emitters: RefCell::new(vec![ui, world]),
			voices: RefCell::new(BTreeMap::new()),
			footsteps: RefCell::new(BTreeMap::new()),
			mix: RefCell::new(Mix::default()),
			user_volumes: RefCell::new(HashMap::new()),
			game_sound_names: RefCell::new(Vec::new()),
			preview: Cell::new(SoundId::NONE),
			bank_loads: Cell::new(0),
			music: RefCell::new(MusicParameters::new()),
			ui_listener: Cell::new(None),
			pending_ui_stops: RefCell::new(Vec::new()),
			staged_ui_stops: RefCell::new(Vec::new()),
		}
	}

	/// Where the interface's sounds are heard from while a game is on: the local player's place with the listener's facing (spec/audio/ui.md
	/// UA9). None in the menus, where a sound has no place.
	pub fn set_ui_listener(
		&self,
		pose: Option<Pose>,
	) {
		self.ui_listener.set(pose);
	}

	/// The pose the interface's sounds are placed at, when a game is on.
	pub fn ui_listener(&self) -> Option<Pose> {
		self.ui_listener.get()
	}

	/// Tells the music a new value of one of its eight parameters; sent to the backend only when it changed (spec/audio/ui.md UA5).
	pub fn set_music_parameter(
		&self,
		name: &str,
		value: f32,
	) {
		if self.music.borrow_mut().set(name, value) {
			self.with_backend(|backend| backend.set_global(name, value));
		}
	}

	/// Moves the music to the state of a screen: `MusicState` 0 to 4.
	pub fn set_music_state(
		&self,
		state: MusicState,
	) {
		self.set_music_parameter(MUSIC_STATE_PARAMETER, state.value());
	}

	/// Starts the sound script `name` on the interface's emitter: on the screen in the menus, from the listener's place and facing while a game is
	/// on (spec/audio/ui.md UA7, UA9). The Lua's `playUISound` and the engine's own interface sounds both come here.
	pub fn play_ui_sound(
		&self,
		name: &str,
		pick: &mut dyn FnMut(usize) -> usize,
	) -> Option<SoundId> {
		let pose = self.ui_listener.get();
		self.with_emitter(UI_EMITTER, |slot, backend, table| match pose {
			Some(pose) => slot.emitter.play_sound_posed(backend, table, name, pose, pick),
			None => slot.emitter.play_sound(backend, table, name, pick),
		})
		.flatten()
	}

	/// Asks for a UI sound to be stopped. The stop goes out at the interface emitter's tick of the frame after the one the call was made in (the
	/// stock's highlight is stopped a frame after the next one starts, spec/audio/ui.md UA11, measured in `quick_sweep`); until then the sound still plays.
	pub fn request_ui_stop(
		&self,
		id: SoundId,
	) {
		self.pending_ui_stops.borrow_mut().push(id);
	}

	/// The interface emitter's tick, once per game frame after the Lua's handlers: stops the sounds that were asked to stop in an earlier frame with
	/// their fade-out, which sends the stop and the release in the same frame (spec/audio/ui.md UA11).
	pub fn tick_ui_emitter(&self) {
		let due = std::mem::replace(
			&mut *self.staged_ui_stops.borrow_mut(),
			std::mem::take(&mut *self.pending_ui_stops.borrow_mut()),
		);
		if due.is_empty() {
			return;
		}
		self.with_emitter(UI_EMITTER, |slot, backend, _| {
			for id in due {
				slot.emitter.stop_sound(backend, id, StopMode::Fade);
			}
		});
	}

	/// The title screen is left for the loading screen: the music moves to its loading state and its volume handle is put back to the option
	/// (spec/audio/ui.md UA21).
	pub fn title_left_for_loading(
		&self,
		music_volume_option: u8,
	) {
		self.set_music_state(MusicState::Loading);
		let volume = f32::from(music_volume_option) / OPTION_VOLUME_STEPS;
		self.with_backend(|backend| backend.set_vca(MUSIC_VCA, volume));
	}

	/// The game has started: the music moves to its game state.
	pub fn game_started(&self) {
		self.set_music_state(MusicState::InGame);
	}

	/// Starts the one music instance of the session (spec/audio/ui.md UA4).
	pub fn start_music(&self) {
		self.with_backend(|backend| backend.start_music());
	}

	/// The timeline markers the music passed since the last call; the title screen's lightning follows the `Lightning` one.
	pub fn take_music_markers(&self) -> Vec<MusicMarker> {
		self.with_backend(|backend| backend.take_music_markers())
	}

	/// Pauses or resumes the game's sound and moves the music to the pause state or back to the game (spec/audio/ui.md UA22).
	pub fn pause_game_sound(
		&self,
		paused: bool,
	) {
		self.with_backend(|backend| backend.pause_game_sound(paused));
		let state = if paused {
			MusicState::PauseMenu
		} else {
			MusicState::InGame
		};
		self.set_music_state(state);
	}

	/// What setting an option does to the mix at once (spec/audio/ui.md UA19, UA5): the sound, music and vehicle-engine volumes move their
	/// handles by the option over ten (a command every time, changed or not), the ambient handle stays at full, the jump-scare volume and the music
	/// library send nothing, and the music action style sets its parameter when it changed.
	pub fn follow_option(
		&self,
		key: &str,
		value: &str,
	) {
		let steps = value.parse::<f32>().ok().map(|number| number / OPTION_VOLUME_STEPS);
		match (key, steps) {
			("soundVolume", Some(volume)) => {
				self.with_backend(|backend| backend.set_vca(EFFECTS_VCA, volume))
			}
			("musicVolume", Some(volume)) => {
				self.with_backend(|backend| backend.set_vca(MUSIC_VCA, volume))
			}
			("vehicleEngineVolume", Some(volume)) => {
				self.with_backend(|backend| backend.set_vca(VEHICLE_ENGINES_VCA, volume));
			}
			("ambientVolume", _) => self.with_backend(|backend| backend.set_vca(AMBIENCE_VCA, 1.0)),
			("musicActionStyle", _) => {
				if let Some(style) = value.parse::<i64>().ok().and_then(action_style_value) {
					self.set_music_parameter(MUSIC_ACTION_STYLE_PARAMETER, style);
				}
			}
			_ => {}
		}
	}

	/// Plays through another backend from now on. Sounds already started stay with the old one.
	pub fn set_backend(
		&self,
		backend: SharedBackend,
	) {
		*self.backend.borrow_mut() = backend;
	}

	/// The backend sounds go through.
	pub fn backend(&self) -> SharedBackend {
		self.backend.borrow().clone()
	}

	/// Replaces the sound scripts the names of `playSound` and `playUISound` are looked up in.
	pub fn set_sound_table(
		&self,
		table: SoundTable,
	) {
		*self.table.borrow_mut() = table;
	}

	/// The sound scripts.
	pub fn table(&self) -> Ref<'_, SoundTable> {
		self.table.borrow()
	}

	/// The slot of the emitter that follows `owner`, made on first use.
	pub fn emitter_of(
		&self,
		owner: Target,
		class: EmitterClass,
	) -> u32 {
		let mut emitters = self.emitters.borrow_mut();
		if let Some(at) = emitters.iter().position(|slot| slot.owner == Some(owner)) {
			return at as u32;
		}
		emitters.push(EmitterSlot::new(EmitterOwner::Object, class, Some(owner)));
		(emitters.len() - 1) as u32
	}

	/// Which Lua class the emitter in a slot shows as.
	pub fn emitter_class(
		&self,
		slot: u32,
	) -> EmitterClass {
		self.emitters.borrow().get(slot as usize).map_or(EmitterClass::Plain, |slot| slot.class)
	}

	/// The emitter in a slot, the backend and the sound scripts, for one call.
	pub fn with_emitter<R>(
		&self,
		slot: u32,
		call: impl FnOnce(&mut EmitterSlot, &mut dyn SoundBackend, &SoundTable) -> R,
	) -> Option<R> {
		let backend = self.backend();
		let mut backend = backend.borrow_mut();
		let table = self.table.borrow();
		let mut emitters = self.emitters.borrow_mut();
		let slot = emitters.get_mut(slot as usize)?;
		Some(call(slot, &mut *backend, &table))
	}

	/// A new emitter that follows nothing (`FMODSoundEmitter.new()`).
	pub fn new_free_emitter(&self) -> u32 {
		let mut emitters = self.emitters.borrow_mut();
		emitters.push(EmitterSlot::new(EmitterOwner::Object, EmitterClass::Plain, None));
		(emitters.len() - 1) as u32
	}

	/// Stops every sound every emitter has playing.
	pub fn stop_every_sound(&self) {
		let backend = self.backend();
		let mut backend = backend.borrow_mut();
		for slot in self.emitters.borrow_mut().iter_mut() {
			slot.emitter.stop_all(&mut *backend, StopMode::Immediate);
		}
	}

	/// The backend for one call.
	pub fn with_backend<R>(
		&self,
		call: impl FnOnce(&mut dyn SoundBackend) -> R,
	) -> R {
		let backend = self.backend();
		let mut backend = backend.borrow_mut();
		call(&mut *backend)
	}

	/// The mix numbers.
	pub fn mix(&self) -> Ref<'_, Mix> {
		self.mix.borrow()
	}

	/// The mix numbers, for changing.
	pub fn mix_mut(&self) -> RefMut<'_, Mix> {
		self.mix.borrow_mut()
	}

	/// The volume a player set on a sound script (`GameSound.setUserVolume`); full until set.
	pub fn user_volume(
		&self,
		name: &str,
	) -> f32 {
		self.user_volumes.borrow().get(name).copied().unwrap_or(FULL_VOLUME)
	}

	/// Remembers the volume a player set on a sound script.
	pub fn set_user_volume(
		&self,
		name: &str,
		volume: f32,
	) {
		self.user_volumes.borrow_mut().insert(name.to_owned(), volume);
	}

	/// The number that stands for the sound script of this name in a Lua object (the same name is always the same number).
	pub fn game_sound_number(
		&self,
		name: &str,
	) -> u32 {
		let mut names = self.game_sound_names.borrow_mut();
		let at = match names.iter().position(|known| known == name) {
			Some(at) => at,
			None => {
				names.push(name.to_owned());
				names.len() - 1
			}
		};
		at as u32
	}

	/// The name of the sound script a Lua object stands for.
	pub fn game_sound_name(
		&self,
		number: u32,
	) -> String {
		self.game_sound_names.borrow().get(number as usize).cloned().unwrap_or_default()
	}

	/// The sound the sound-script preview started last.
	pub fn preview(&self) -> SoundId {
		self.preview.get()
	}

	/// Notes the sound a preview started.
	pub fn set_preview(
		&self,
		id: SoundId,
	) {
		self.preview.set(id);
	}

	/// Adds or replaces a voice of the bank.
	pub fn add_voice(
		&self,
		voice: Voice,
	) {
		self.voices.borrow_mut().insert(voice.alias.clone(), voice);
	}

	/// Adds or replaces a footstep set of the bank.
	pub fn add_footstep(
		&self,
		set: FootstepSet,
	) {
		self.footsteps.borrow_mut().insert(set.alias.clone(), set);
	}

	/// The voice with this alias, for the engine side that picks a zombie's or a survivor's voice.
	pub fn voice(
		&self,
		alias: &str,
	) -> Option<Voice> {
		self.voices.borrow().get(alias).cloned()
	}

	/// The footstep set with this alias, for the engine side that plays steps.
	pub fn footstep(
		&self,
		alias: &str,
	) -> Option<FootstepSet> {
		self.footsteps.borrow().get(alias).cloned()
	}

	/// How many voices the bank holds.
	pub fn voice_count(&self) -> usize {
		self.voices.borrow().len()
	}

	/// How many footstep sets the bank holds.
	pub fn footstep_count(&self) -> usize {
		self.footsteps.borrow().len()
	}

	/// How many times the sound bank loader has been run.
	pub fn bank_load_count(&self) -> u32 {
		self.bank_loads.get()
	}

	pub(super) fn note_bank_load(&self) {
		self.bank_loads.set(self.bank_loads.get() + 1);
	}
}

impl EmitterSlot {
	fn new(
		owner: EmitterOwner,
		class: EmitterClass,
		follows: Option<Target>,
	) -> EmitterSlot {
		EmitterSlot {
			emitter: Emitter::new(owner),
			class,
			owner: follows,
			parameters: HashMap::new(),
		}
	}

	/// Remembers that a parameter was set on a sound.
	pub fn note_parameter(
		&mut self,
		id: SoundId,
		name: &str,
	) {
		let names = self.parameters.entry(id).or_default();
		if !names.iter().any(|known| known == name) {
			names.push(name.to_owned());
		}
	}

	/// Whether a parameter was set on a sound.
	pub fn is_using_parameter(
		&self,
		id: SoundId,
		name: &str,
	) -> bool {
		self.parameters.get(&id).is_some_and(|names| names.iter().any(|known| known == name))
	}
}

/// A position as the backend takes it.
pub fn vec3(position: [f64; 3]) -> Vec3 {
	Vec3::new(position[0] as f32, position[1] as f32, position[2] as f32)
}
