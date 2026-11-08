//! The save plugin: the systems that write the dirty chunks of the world back to the save's chunk files.

use std::path::Path;

use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_stages::{SimStage, insert_unless_present};
use pz_world::WorldPlugin;
use pz_world::build::{SaveOverlay, WorldBuildError};

use crate::ecs::resources::save_flag::SaveFlag;
use crate::ecs::resources::save_report::SaveReport;
use crate::ecs::resources::save_trigger::SaveTrigger;
use crate::ecs::systems::collect_dirty_chunks::collect_dirty_chunks;
use crate::ecs::systems::mark_chunks_saved::mark_chunks_saved;
use crate::ecs::systems::raise_autosave::{a_save_is_requested, raise_autosave, saves_on_a_timer};
use crate::ecs::systems::raise_flagged_save::raise_flagged_save;
use crate::ecs::systems::read_saved_files::read_saved_files;
use crate::ecs::systems::report_save::report_save;
use crate::ecs::systems::rewrite_chunk_files::rewrite_chunk_files;
use crate::ecs::systems::write_chunk_files::write_chunk_files;

/// Gives an app the systems of a save over the save folder it was made with.
///
/// The save layer is one reader of what changed in the world (ecs.md 9.5): a save collects the chunks the world marks dirty, reads
/// their files, rewrites them, writes them and tells the world they are on disk. It runs in the tick after [`SaveTrigger::request`].
/// The default stage is the last of the tick, so the whole tick's edits are in the file; a host can choose another.
pub struct SavePlugin {
	save: std::sync::Mutex<Option<SaveOverlay>>,
	stage: SimStage,
	interval_ticks: Option<u32>,
	flag: Option<SaveFlag>,
}

impl SavePlugin {
	/// A plugin over the save folder `folder`, which holds `map/` and `WorldDictionary.bin`. `install` is the game install, which names
	/// the item types the dictionary's ids stand for. Problems in the save go to `problems`.
	pub fn open(
		folder: &Path,
		install: &Path,
		problems: &mut Vec<String>,
	) -> Result<SavePlugin, WorldBuildError> {
		Ok(SavePlugin::over(SaveOverlay::open(folder, install, problems)?))
	}

	/// A plugin over a save that is already open.
	pub fn over(save: SaveOverlay) -> SavePlugin {
		SavePlugin {
			save: std::sync::Mutex::new(Some(save)),
			stage: SimStage::Audio,
			interval_ticks: None,
			flag: None,
		}
	}

	/// Saves by itself every `interval_ticks` ticks as well as when asked.
	pub fn every(
		mut self,
		interval_ticks: u32,
	) -> SavePlugin {
		self.interval_ticks = Some(interval_ticks);
		self
	}

	/// Also saves when `flag` is raised (by a signal handler or another thread).
	pub fn asked_by(
		mut self,
		flag: std::sync::Arc<std::sync::atomic::AtomicBool>,
	) -> SavePlugin {
		self.flag = Some(SaveFlag(flag));
		self
	}

	/// Runs the save systems in `stage` instead of the last stage of the tick.
	pub fn in_stage(
		mut self,
		stage: SimStage,
	) -> SavePlugin {
		self.stage = stage;
		self
	}
}

impl Plugin for SavePlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![WorldPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		let held = self.save.lock().expect("the plugin's save lock").take();
		if let Some(save) = held {
			ctx.resources.insert(save);
		}
		insert_unless_present(
			ctx,
			self.interval_ticks.map_or_else(SaveTrigger::default, SaveTrigger::every),
		);
		insert_unless_present(ctx, SaveReport::default());
		let stage = self.stage;
		if let Some(flag) = &self.flag {
			ctx.resources.insert(flag.clone());
			ctx.add_system(stage, raise_flagged_save);
		}
		ctx.add_system(stage, raise_autosave).run_if(saves_on_a_timer);
		ctx.add_system(stage, collect_dirty_chunks).run_if(a_save_is_requested);
		ctx.add_system(stage, read_saved_files).run_if(a_save_is_requested);
		ctx.add_system(stage, rewrite_chunk_files).run_if(a_save_is_requested);
		ctx.add_system(stage, write_chunk_files).run_if(a_save_is_requested);
		ctx.add_system(stage, mark_chunks_saved).run_if(a_save_is_requested);
		ctx.add_system(stage, report_save).run_if(a_save_is_requested);
	}
}
