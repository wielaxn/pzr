//! Reading every script file once and giving each block kind's reader its blocks: items, fluids and energies,
//! craft recipes; then linking recipes to items as the world start does (spec item-scripts.md "Files and
//! order"; script-kinds.md; craft-recipes.md O6).

use pz_data::DataError;
use pz_data::script::{
	Block, DefinitionOrigin, ScriptFile, ScriptSource, read_all_script_files, read_script_texts,
};
use pz_data_characters::character_definitions::{CharacterCatalog, CharacterReader};
use pz_data_characters::ragdolls::{
	HitReactionCatalog, HitReactionReader, RagdollCatalog, RagdollReader,
};
use pz_data_characters::timed_actions::{TimedActionCatalog, TimedActionReader};
use pz_data_entity_scripts::entities::{EntityCatalog, EntityReader};
use pz_data_entity_scripts::xui_skins::{SkinCatalog, SkinReader};
use pz_data_items::evolved_recipes::EvolvedRecipeCatalog;
use pz_data_items::fixings::{FixingCatalog, FixingReader};
use pz_data_items::fluids::FluidCatalog;
use pz_data_items::item_world::{ItemWorld, ItemWorldReaders};
use pz_data_items::items::ItemLoad;
use pz_data_items::recipes::{
	RecipeCatalog, WorldStartError, resolve_linked_items, view::LineContext,
};
use pz_data_items::unused_kinds::{UnusedKindCatalog, UnusedKindReaders};
use pz_data_presentation::model_scripts::{ModelCatalog, ModelReader};
use pz_data_presentation::small_kinds::{SmallKindCatalog, SmallKindReaders};
use pz_data_presentation::sound_scripts::{SoundCatalog, SoundReader};
use pz_data_vehicles::{VehicleCatalog, VehicleReader};

/// Everything the script readers produced from one install and its mods.
#[derive(Debug, Clone, Default)]
pub struct LoadedScripts {
	pub items: ItemLoad,
	pub fluids: FluidCatalog,
	pub recipes: RecipeCatalog,
	pub evolved_recipes: EvolvedRecipeCatalog,
	pub fixings: FixingCatalog,
	pub timed_actions: TimedActionCatalog,
	pub models: ModelCatalog,
	pub sounds: SoundCatalog,
	pub vehicles: VehicleCatalog,
	pub characters: CharacterCatalog,
	pub small_kinds: SmallKindCatalog,
	pub ragdolls: RagdollCatalog,
	pub hit_reactions: HitReactionCatalog,
	pub skins: SkinCatalog,
	pub entities: EntityCatalog,
	pub unused_kinds: UnusedKindCatalog,
	/// V7: the errors that refuse the world (empty when it can start).
	pub world_start_errors: Vec<WorldStartError>,
}

impl LoadedScripts {
	/// The line context recipe values are computed against (all-items order, items by tag).
	pub fn line_context(&self) -> LineContext<'_> {
		LineContext::new(&self.items.catalog, &self.fluids, &self.recipes.modules)
	}

	/// N6, K11, L5: the errors the entity, skin and unused-kind scripts raise once everything is read.
	fn script_world_start_errors(&self) -> Vec<WorldStartError> {
		let skin_error = self.skins.build_error.iter().map(|reason| WorldStartError {
			subject: "xuiSkin".to_owned(),
			reason: reason.clone(),
		});
		let mut errors: Vec<WorldStartError> = skin_error.collect();
		errors.extend(self.entities.script_errors());
		errors.extend(self.unused_kinds.world_start_errors(&self.fluids));
		errors
	}

	/// U6: applies the first reads of the linked recipe values in the order Lua reads the items (full types).
	pub fn read_recipe_values_in_order(&mut self, read_order: &[String]) {
		resolve_linked_items(&mut self.items.catalog, &self.recipes, read_order);
	}
}

/// The readers of every block kind, fed module by module.
#[derive(Default)]
struct Readers {
	item_world: ItemWorldReaders,
	fixings: FixingReader,
	timed_actions: TimedActionReader,
	models: ModelReader,
	sounds: SoundReader,
	vehicles: VehicleReader,
	characters: CharacterReader,
	small_kinds: SmallKindReaders,
	ragdolls: RagdollReader,
	hit_reactions: HitReactionReader,
	skins: SkinReader,
	entities: EntityReader,
	unused_kinds: UnusedKindReaders,
}

impl Readers {
	fn read_module(&mut self, module: &Block<'_>, origin: DefinitionOrigin<'_>) {
		self.item_world.read_module(module, origin);
		self.fixings.read_module(module, origin);
		self.timed_actions.read_module(module, origin);
		self.models.read_module(module, origin);
		self.sounds.read_module(module, origin);
		self.vehicles.read_module(module, origin);
		self.characters.read_module(module, origin);
		self.small_kinds.read_module(module, origin);
		self.ragdolls.read_module(module, origin);
		self.hit_reactions.read_module(module, origin);
		self.skins.read_module(module, origin);
		self.entities.read_module(module, origin);
		self.unused_kinds.read_module(module, origin);
	}

	/// Registers everything, links the recipes to the items (O6) and collects the world-start errors.
	fn finish(self, file_problems: Vec<pz_data::script::LoadProblem>) -> LoadedScripts {
		let mut world = self.item_world.finish();
		let hit_reactions = self.hit_reactions.finish(&world.items.catalog);
		let entities = self.entities.finish(world.items.registry_len);
		let vehicles = self.vehicles.finish(&world.items.catalog);
		let timed_actions = self.timed_actions.finish();
		world.items.problems.extend(file_problems);
		world.recipes.timed_actions = timed_actions
			.actions
			.iter()
			.map(|action| action.full_type())
			.collect();
		let mut errors = world.world_start_errors();
		let ItemWorld {
			items,
			fluids,
			recipes,
			evolved_recipes,
			..
		} = world;
		let mut loaded = LoadedScripts {
			items,
			fluids,
			recipes,
			evolved_recipes,
			fixings: self.fixings.finish(),
			timed_actions,
			models: self.models.finish(),
			sounds: self.sounds.finish(),
			vehicles,
			characters: self.characters.finish(),
			small_kinds: self.small_kinds.finish(),
			ragdolls: self.ragdolls.finish(),
			hit_reactions,
			skins: self.skins.finish(),
			entities,
			unused_kinds: self.unused_kinds.finish(),
			world_start_errors: Vec::new(),
		};
		errors.extend(loaded.script_world_start_errors());
		loaded.world_start_errors = errors;
		loaded
	}
}

/// Reads every script file of the sources (base game first, then mods in enabled order) once, and links the
/// recipes to the items (O6).
pub fn load_scripts(sources: &[ScriptSource]) -> Result<LoadedScripts, DataError> {
	let mut readers = Readers::default();
	let file_problems = read_all_script_files(sources, |module, origin| {
		readers.read_module(module, origin)
	})?;
	Ok(readers.finish(file_problems))
}

/// Why the world cannot start.
#[derive(Debug)]
pub enum WorldLoadError {
	/// Install files could not be read.
	Data(DataError),
	/// V7: every script was read, and these errors refuse the world, each naming the recipe (or fluid or item) and
	/// the reason.
	Refused(Vec<WorldStartError>),
}

impl std::fmt::Display for WorldLoadError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			WorldLoadError::Data(e) => write!(f, "{e}"),
			WorldLoadError::Refused(errors) => {
				writeln!(
					f,
					"the world cannot start because of {} script errors:",
					errors.len()
				)?;
				errors.iter().try_for_each(|e| writeln!(f, "  {e}"))
			}
		}
	}
}

impl std::error::Error for WorldLoadError {}

/// V7: reads every script and starts the world only when no world-start error was found; reading errors (V1) only
/// removed their recipe or item.
pub fn load_world(sources: &[ScriptSource]) -> Result<LoadedScripts, WorldLoadError> {
	let loaded = load_scripts(sources).map_err(WorldLoadError::Data)?;
	world_or_refusal(loaded)
}

/// The loaded scripts, or the refusal when a world-start error was found (V7).
pub fn world_or_refusal(loaded: LoadedScripts) -> Result<LoadedScripts, WorldLoadError> {
	if loaded.world_start_errors.is_empty() {
		Ok(loaded)
	} else {
		Err(WorldLoadError::Refused(loaded.world_start_errors))
	}
}

/// The same as [`load_scripts`] for files given as text, already in load order (tests and tools).
pub fn load_script_texts(files: &[(ScriptFile, String)]) -> LoadedScripts {
	let mut readers = Readers::default();
	let problems = read_script_texts(files, |module, origin| readers.read_module(module, origin));
	readers.finish(problems)
}

#[cfg(test)]
mod tests;
