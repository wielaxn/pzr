//! Helpers of the stock-install tests: the install's data, a small app with the generic animation plugin, the oracle traces. The tests skip
//! with a message when `.local` is missing.

#![allow(dead_code)]

pub mod face_script;
pub mod melee_game;
pub mod player_game;
pub mod traversal;

use std::path::PathBuf;

use pz_animation::install::{load_animation_library, load_clip_store};
use pz_animation::{
	ActorAnimationPlugin, AnimationBundle, AnimationLibrary, AnimationVariables, Animator,
	ClipStore, RootMotion, animation_bundle,
};
use pz_core::local_config::{oracle_install, repo_root};
use pz_entities::hecs::Entity;
use pz_entities::{App, Runner, Stepping};
use pz_stages::SimStage;

/// The `media` folder of the install, or `None` with a message.
pub fn media() -> Option<PathBuf> {
	match oracle_install() {
		Ok(install)
			if install.join("media/actiongroups").is_dir()
				&& install.join("media/anims_X").is_dir() =>
		{
			Some(install.join("media"))
		}
		other => {
			eprintln!("skipped: no install configured ({other:?})");
			None
		}
	}
}

/// The oracle trace of the locomotion run (`tests/oracle/anim/trace_locomotion.lua`, run `anim_loco2`), or `None` with a message.
pub fn locomotion_trace() -> Option<Vec<serde_json::Value>> {
	let path =
		repo_root().join(".local/motion/anim_loco2-20261108T051933Z-dcd6e7/mod_output.jsonl");
	let Ok(text) = std::fs::read_to_string(&path) else {
		eprintln!("skipped: no trace at {}", path.display());
		return None;
	};
	Some(
		text.lines()
			.filter_map(|line| serde_json::from_str(line).ok())
			.filter(|row: &serde_json::Value| row["kind"] == "anim")
			.collect(),
	)
}

/// An app that animates actors of the given kinds at 60 updates a second.
pub struct Rig {
	pub runner: Runner,
}

impl Rig {
	pub fn new(
		media: &std::path::Path,
		kinds: &[&str],
		clip_folders: &[&str],
	) -> Rig {
		let library = load_animation_library(media, kinds).expect("the animation data reads");
		let clips: ClipStore = load_clip_store(media, clip_folders, 4).expect("the clips read");
		let mut app = App::new(&SimStage::ALL);
		app.resources.insert(library);
		app.resources.insert(clips);
		app.add_plugin(ActorAnimationPlugin);
		let mut runner = app.finish().expect("the plugin plans");
		runner.set_stepping(Stepping::Fixed {
			tick_rate: 60.0,
			max_catch_up: 5,
		});
		Rig {
			runner,
		}
	}

	pub fn spawn(
		&mut self,
		kind: &str,
		variables: AnimationVariables,
	) -> Entity {
		let bundle: AnimationBundle = {
			let library = self.runner.resources.read::<AnimationLibrary>().expect("the library");
			animation_bundle(&library, kind, variables).expect("the kind is in the library")
		};
		self.runner.world.spawn(bundle)
	}

	pub fn tick(&mut self) {
		self.runner.tick();
	}

	/// Changes the update rate: the stock animates a far-away zombie in steps of 16 client updates, which a rig of 3.75 updates a second
	/// stands for.
	pub fn set_update_rate(
		&mut self,
		per_second: f64,
	) {
		self.runner.set_stepping(Stepping::Fixed {
			tick_rate: per_second,
			max_catch_up: 5,
		});
	}

	pub fn variables(
		&mut self,
		actor: Entity,
	) -> pz_entities::hecs::RefMut<'_, AnimationVariables> {
		self.runner.world.get::<&mut AnimationVariables>(actor).expect("variables")
	}

	pub fn state(
		&self,
		actor: Entity,
	) -> (String, Vec<String>) {
		let machine =
			self.runner.world.get::<&pz_animation::ActionMachine>(actor).expect("machine");
		(machine.0.current.clone(), machine.0.children.clone())
	}

	/// The weight of each clip now: the sum over the tracks that play it, in the order the clips first appear.
	pub fn clip_weights(
		&self,
		actor: Entity,
	) -> Vec<(String, f32)> {
		let animator = self.runner.world.get::<&Animator>(actor).expect("animator");
		let mut weights: Vec<(String, f32)> = Vec::new();
		for layer in &animator.layers {
			for live in layer.nodes.iter().filter(|live| !live.held) {
				for track in &live.tracks {
					add_weight(&mut weights, &track.clip, live.weight() * track.share);
				}
			}
			for transition in &layer.transitions {
				add_weight(&mut weights, &transition.clip, transition.weight());
			}
		}
		weights
	}

	pub fn motion(
		&self,
		actor: Entity,
	) -> RootMotion {
		*self.runner.world.get::<&RootMotion>(actor).expect("root motion")
	}
}

fn add_weight(
	weights: &mut Vec<(String, f32)>,
	clip: &str,
	weight: f32,
) {
	match weights.iter_mut().find(|(name, _)| name.eq_ignore_ascii_case(clip)) {
		Some((_, total)) => *total += weight,
		None => weights.push((clip.to_owned(), weight)),
	}
}

/// The oracle trace with a row per update and the animation variables (`tests/oracle/anim/trace_turns.lua`, run `anim_turns`; or
/// `trace_alternate.lua`, run `anim_alt`), or `None` with a message.
pub fn variable_trace(label: &str) -> Option<Vec<serde_json::Value>> {
	let dir = repo_root().join(".local/motion");
	let found =
		std::fs::read_dir(&dir).ok()?.filter_map(Result::ok).map(|entry| entry.path()).find(
			|path| {
				path.file_name()
					.and_then(|name| name.to_str())
					.is_some_and(|name| name.starts_with(&format!("{label}-")))
			},
		);
	let Some(path) = found.map(|dir| dir.join("mod_output.jsonl")) else {
		eprintln!("skipped: no trace {label}");
		return None;
	};
	let text = std::fs::read_to_string(&path).ok()?;
	Some(
		text.lines()
			.filter_map(|line| serde_json::from_str(line).ok())
			.filter(|row: &serde_json::Value| row["kind"] == "anim")
			.collect(),
	)
}
