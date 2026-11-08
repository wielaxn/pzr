//! The shared reader of the small script kinds (spec `spec/data/small-kinds.md` K1 to K4): one `KindReader` per
//! kind collects the blocks of that kind from every module block, in load order, as [`SmallScript`]s.
//! Used by the small kinds and by the string lists, filters and legacy recipes.

use super::{
	Block, DefinitionOrigin, LoadProblem, ScriptObject, ScriptRegistry, name_without_kind_word,
	read_generic_block,
};

/// A script kind read by [`KindReader`].
pub trait SmallScript: ScriptObject {
	/// The block kind word (`mannequin`, `soundTimeline`, ...).
	const KIND: &'static str;

	/// A script no definition was applied to yet.
	fn new(module: &str, name: &str) -> Self;

	/// K1, K3: applies one definition (the identity already lists it); an error removes the script.
	fn apply_block(&mut self, block: &Block<'_>) -> Result<(), String>;
}

/// Collects the scripts of one small kind in load order.
pub struct KindReader<T: SmallScript> {
	registry: ScriptRegistry<T>,
}

impl<T: SmallScript> Default for KindReader<T> {
	fn default() -> Self {
		KindReader {
			registry: ScriptRegistry::new(T::KIND),
		}
	}
}

impl<T: SmallScript> KindReader<T> {
	/// Reads the blocks of this kind in one module block. K1: the name is the header after the exact kind word,
	/// which is removed everywhere in it; the block is read again with the generic block rules.
	pub fn read_module(&mut self, module: &Block<'_>, origin: DefinitionOrigin<'_>) {
		let module_name = module.name();
		self.registry.note_module(module_name);
		for block in module.children().filter(|b| b.kind() == T::KIND) {
			let name = name_without_kind_word(block.header, T::KIND);
			self.registry.define(
				(module_name, &name),
				block.text,
				origin,
				|| T::new(module_name, &name),
				|script| match read_generic_block(block.text) {
					Some(reread) => script.apply_block(&reread),
					None => Err("the definition holds no block".to_owned()),
				},
			);
		}
	}

	/// The scripts that loaded, in list order (hash order of the names).
	pub fn finish(self) -> (Vec<T>, Vec<LoadProblem>) {
		self.registry.finish()
	}
}
