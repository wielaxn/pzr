//! The emitter: the model of the Lua-visible sound source that an object, a character or a vehicle owns.
//!
//! It turns "play script sound `X` on this emitter" into a choice of clip (uniformly at random, spec data.sounds.parse.001)
//! and a `play` call, and keeps the ids it started so they can be stopped, moved and asked about together.
//! What the clip's own volume and pitch do to the played sound is not applied: no trace or spec says yet (task A5).

use std::path::Path;

use crate::logic::catalogue::EVENT_PATH_PREFIX;
use crate::logic::ids::SoundId;
use crate::logic::pose::{Pose, Vec3};
use crate::logic::sound_backend::{Placement, SoundBackend, StopMode};
use crate::logic::sound_table::{SoundClip, SoundScript, SoundTable};

/// What owns an emitter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmitterOwner {
	/// The interface: sounds are on the screen, with no position.
	Ui,
	/// A place in the world that belongs to no object.
	World,
	/// A world object (door, generator, television).
	Object,
	/// A character (player, zombie, animal).
	Character,
	/// A vehicle.
	Vehicle,
}

/// A sound the emitter started.
#[derive(Debug, Clone, PartialEq)]
struct EmittedSound {
	id: SoundId,
	script: String,
}

/// A sound source that follows its owner.
#[derive(Debug, Clone)]
pub struct Emitter {
	owner: EmitterOwner,
	position: Option<Vec3>,
	sounds: Vec<EmittedSound>,
}

impl Emitter {
	/// An emitter that is not anywhere yet. Sounds it starts are on the screen until [`Emitter::set_position`].
	pub fn new(owner: EmitterOwner) -> Emitter {
		Emitter {
			owner,
			position: None,
			sounds: Vec::new(),
		}
	}

	/// What owns it.
	pub fn owner(&self) -> EmitterOwner {
		self.owner
	}

	/// Where it is, if anywhere.
	pub fn position(&self) -> Option<Vec3> {
		self.position
	}

	/// Moves the emitter and every sound it has playing.
	pub fn set_position(
		&mut self,
		backend: &mut dyn SoundBackend,
		position: Vec3,
	) {
		self.position = Some(position);
		let pose = pose_of(position);
		self.forget_ended(backend);
		for sound in &self.sounds {
			backend.set_pose(sound.id, pose);
		}
	}

	/// Plays the sound script of this name: picks one of its clips with `pick` (given the number of clips, it answers an
	/// index below it) and starts it. A name the table does not hold plays nothing and answers none.
	pub fn play_sound(
		&mut self,
		backend: &mut dyn SoundBackend,
		table: &SoundTable,
		name: &str,
		pick: &mut dyn FnMut(usize) -> usize,
	) -> Option<SoundId> {
		let placement = self.placement();
		self.play_sound_placed(backend, table, name, placement, pick)
	}

	/// Plays the sound script of this name at a place given for this one sound; the emitter itself does not move.
	pub fn play_sound_at(
		&mut self,
		backend: &mut dyn SoundBackend,
		table: &SoundTable,
		name: &str,
		position: Vec3,
		pick: &mut dyn FnMut(usize) -> usize,
	) -> Option<SoundId> {
		let placement = match self.owner {
			EmitterOwner::Ui => Placement::Screen,
			_ => Placement::World(pose_of(position)),
		};
		self.play_sound_placed(backend, table, name, placement, pick)
	}

	/// Plays the script sound from a given pose, whatever kind of emitter this is: the interface's sounds while a game is on are placed where the
	/// listener is, with its facing (spec/audio/ui.md UA9).
	pub fn play_sound_posed(
		&mut self,
		backend: &mut dyn SoundBackend,
		table: &SoundTable,
		name: &str,
		pose: Pose,
		pick: &mut dyn FnMut(usize) -> usize,
	) -> Option<SoundId> {
		self.play_sound_placed(backend, table, name, Placement::World(pose), pick)
	}

	fn play_sound_placed(
		&mut self,
		backend: &mut dyn SoundBackend,
		table: &SoundTable,
		name: &str,
		placement: Placement,
		pick: &mut dyn FnMut(usize) -> usize,
	) -> Option<SoundId> {
		let script = table.get(name)?;
		let clip = script.clips.get(pick(script.clips.len()))?;
		let id = start_clip(backend, script, clip, placement)?;
		self.sounds.push(EmittedSound {
			id,
			script: name.to_owned(),
		});
		Some(id)
	}

	/// Whether the sound is one this emitter started and has not been seen to end.
	pub fn owns(
		&self,
		id: SoundId,
	) -> bool {
		self.sounds.iter().any(|sound| sound.id == id)
	}
	fn placement(&self) -> Placement {
		match (self.owner, self.position) {
			(EmitterOwner::Ui, _) | (_, None) => Placement::Screen,
			(_, Some(position)) => Placement::World(pose_of(position)),
		}
	}

	/// Stops one of this emitter's sounds; false when it is not one of its playing sounds.
	pub fn stop_sound(
		&mut self,
		backend: &mut dyn SoundBackend,
		id: SoundId,
		mode: StopMode,
	) -> bool {
		let Some(index) = self.sounds.iter().position(|sound| sound.id == id) else {
			return false;
		};
		self.sounds.swap_remove(index);
		backend.stop(id, mode);
		true
	}

	/// Stops every sound the script of this name started here; answers how many.
	pub fn stop_sound_by_name(
		&mut self,
		backend: &mut dyn SoundBackend,
		name: &str,
		mode: StopMode,
	) -> usize {
		let (matching, rest): (Vec<_>, Vec<_>) =
			std::mem::take(&mut self.sounds).into_iter().partition(|sound| sound.script == name);
		self.sounds = rest;
		for sound in &matching {
			backend.stop(sound.id, mode);
		}
		matching.len()
	}

	/// Stops everything this emitter has playing.
	pub fn stop_all(
		&mut self,
		backend: &mut dyn SoundBackend,
		mode: StopMode,
	) {
		for sound in self.sounds.drain(..) {
			backend.stop(sound.id, mode);
		}
	}

	/// Whether one of this emitter's sounds is still playing.
	pub fn is_playing(
		&self,
		backend: &dyn SoundBackend,
		id: SoundId,
	) -> bool {
		self.sounds.iter().any(|sound| sound.id == id) && backend.is_playing(id)
	}

	/// Whether a sound of the script of this name is still playing here.
	pub fn is_playing_name(
		&self,
		backend: &dyn SoundBackend,
		name: &str,
	) -> bool {
		self.sounds.iter().any(|sound| sound.script == name && backend.is_playing(sound.id))
	}

	/// Whether nothing of this emitter is playing.
	pub fn is_empty(
		&self,
		backend: &dyn SoundBackend,
	) -> bool {
		!self.sounds.iter().any(|sound| backend.is_playing(sound.id))
	}

	/// Sets the volume of every sound playing here.
	pub fn set_volume_all(
		&mut self,
		backend: &mut dyn SoundBackend,
		volume: f32,
	) {
		self.forget_ended(backend);
		for sound in &self.sounds {
			backend.set_volume(sound.id, volume);
		}
	}

	/// The ids of the sounds started here that have not been seen to end.
	pub fn sound_ids(&self) -> Vec<SoundId> {
		self.sounds.iter().map(|sound| sound.id).collect()
	}

	fn forget_ended(
		&mut self,
		backend: &dyn SoundBackend,
	) {
		self.sounds.retain(|sound| backend.is_playing(sound.id));
	}
}

fn start_clip(
	backend: &mut dyn SoundBackend,
	script: &SoundScript,
	clip: &SoundClip,
	placement: Placement,
) -> Option<SoundId> {
	if let Some(event) = &clip.event {
		let path = format!("{EVENT_PATH_PREFIX}{event}");
		return Some(backend.play(&path, placement, &[]));
	}
	let file = clip.file.as_deref()?;
	Some(backend.play_stream(Path::new(file), script.master.name(), script.looped))
}

fn pose_of(position: Vec3) -> Pose {
	Pose::at(position.x, position.y, position.z)
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::backend::recording::{RecordedCall, Recording};

	fn table() -> SoundTable {
		let mut table = SoundTable::new();
		let mut door = SoundScript::new("DoorOpen");
		door.clips =
			vec![SoundClip::event("Object/Door/Open"), SoundClip::event("Object/Door/Open2")];
		table.insert(door);
		let mut tutorial = SoundScript::new("TutorialZombie");
		tutorial.clips = vec![SoundClip::file("media/sound/fzombierand5.wav")];
		tutorial.looped = true;
		table.insert(tutorial);
		table
	}

	fn pick_last(count: usize) -> usize {
		count - 1
	}

	#[test]
	fn the_clip_the_picker_chooses_is_the_event_that_starts() {
		let mut backend = Recording::new();
		let mut emitter = Emitter::new(EmitterOwner::Object);
		let id = emitter.play_sound(&mut backend, &table(), "DoorOpen", &mut pick_last);
		assert!(id.is_some());
		let RecordedCall::Play {
			event,
			placement,
			..
		} = &backend.calls()[0]
		else {
			panic!("first call should be a play");
		};
		assert_eq!(event, "event:/Object/Door/Open2");
		assert_eq!(*placement, Placement::Screen);
	}

	#[test]
	fn a_name_the_table_does_not_hold_plays_nothing() {
		let mut backend = Recording::new();
		let mut emitter = Emitter::new(EmitterOwner::Object);
		assert_eq!(emitter.play_sound(&mut backend, &table(), "NoSuch", &mut pick_last), None);
		assert!(backend.calls().is_empty());
	}

	#[test]
	fn a_file_clip_streams_the_file_on_the_group_of_its_master_and_loops_as_the_script_does() {
		let mut backend = Recording::new();
		let mut emitter = Emitter::new(EmitterOwner::World);
		emitter.play_sound(&mut backend, &table(), "TutorialZombie", &mut pick_last);
		let RecordedCall::PlayStream {
			file,
			group,
			looped,
			..
		} = &backend.calls()[0]
		else {
			panic!("first call should be a stream");
		};
		assert_eq!(file, Path::new("media/sound/fzombierand5.wav"));
		assert_eq!((group.as_str(), *looped), ("Primary", true));
	}

	#[test]
	fn an_emitter_with_a_position_plays_in_the_world_and_moves_its_sounds() {
		let mut backend = Recording::new();
		let mut emitter = Emitter::new(EmitterOwner::Object);
		emitter.set_position(&mut backend, Vec3::new(10.0, 20.0, 0.0));
		let id = emitter.play_sound(&mut backend, &table(), "DoorOpen", &mut pick_last).unwrap();
		assert_eq!(backend.silent().sound_pose(id), Some(Pose::at(10.0, 20.0, 0.0)));
		emitter.set_position(&mut backend, Vec3::new(11.0, 20.0, 0.0));
		assert_eq!(backend.silent().sound_pose(id), Some(Pose::at(11.0, 20.0, 0.0)));
	}

	#[test]
	fn an_interface_emitter_stays_on_the_screen_even_with_a_position() {
		let mut backend = Recording::new();
		let mut emitter = Emitter::new(EmitterOwner::Ui);
		emitter.set_position(&mut backend, Vec3::new(1.0, 1.0, 0.0));
		let id = emitter.play_sound(&mut backend, &table(), "DoorOpen", &mut pick_last).unwrap();
		assert_eq!(backend.silent().sound_pose(id), None);
	}

	#[test]
	fn stopping_by_id_by_name_and_all() {
		let mut backend = Recording::new();
		let mut emitter = Emitter::new(EmitterOwner::Object);
		let table = table();
		let a = emitter.play_sound(&mut backend, &table, "DoorOpen", &mut pick_last).unwrap();
		let b = emitter.play_sound(&mut backend, &table, "DoorOpen", &mut pick_last).unwrap();
		let c = emitter.play_sound(&mut backend, &table, "TutorialZombie", &mut pick_last).unwrap();
		assert!(emitter.is_playing(&backend, a));
		assert!(emitter.is_playing_name(&backend, "TutorialZombie"));
		assert!(emitter.stop_sound(&mut backend, a, StopMode::Immediate));
		assert!(!emitter.stop_sound(&mut backend, a, StopMode::Immediate));
		assert!(!backend.is_playing(a));
		assert_eq!(emitter.stop_sound_by_name(&mut backend, "DoorOpen", StopMode::Fade), 1);
		assert!(!backend.is_playing(b));
		assert!(!emitter.is_empty(&backend));
		emitter.stop_all(&mut backend, StopMode::Immediate);
		assert!(!backend.is_playing(c));
		assert!(emitter.is_empty(&backend));
	}

	#[test]
	fn an_emitter_does_not_claim_a_sound_another_emitter_started() {
		let mut backend = Recording::new();
		let table = table();
		let mut first = Emitter::new(EmitterOwner::Object);
		let second = Emitter::new(EmitterOwner::Object);
		let id = first.play_sound(&mut backend, &table, "DoorOpen", &mut pick_last).unwrap();
		assert!(!second.is_playing(&backend, id));
	}
}
