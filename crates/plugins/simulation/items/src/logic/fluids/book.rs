//! The fluid definitions a container needs to blend and colour its contents, found by id or by name.

use pz_data_items::fluids::{BlendFilter, FluidCatalog};

/// A fluid in a [`FluidBook`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FluidId(usize);

/// What the blend and colour rules read from one fluid definition.
#[derive(Debug, Clone, PartialEq)]
pub struct FluidInfo {
	pub name: String,
	/// Category positions in the fixed category order (fluids.md F5).
	pub categories: Vec<usize>,
	pub whitelist: Option<BlendFilter>,
	pub blacklist: Option<BlendFilter>,
	/// Red, green and blue as 0 to 1 (fluids.md F4).
	pub colour: [f32; 3],
}

/// Every fluid definition, in the catalog's order.
#[derive(Debug, Clone, Default)]
pub struct FluidBook {
	fluids: Vec<FluidInfo>,
}

impl FluidBook {
	/// Gathers the blend lists, categories and colours of the loaded fluid definitions.
	pub fn from_catalog(catalog: &FluidCatalog) -> FluidBook {
		let fluids = catalog
			.fluids
			.iter()
			.map(|definition| FluidInfo {
				name: definition.identity.name.clone(),
				categories: definition.categories.clone(),
				whitelist: definition.blend_whitelist.clone(),
				blacklist: definition.blend_blacklist.clone(),
				colour: definition.shown_colour().0,
			})
			.collect();
		FluidBook {
			fluids,
		}
	}

	/// A book of the given definitions (for tests and mods that define fluids in code).
	pub fn from_infos(fluids: Vec<FluidInfo>) -> FluidBook {
		FluidBook {
			fluids,
		}
	}

	/// `Fluid.Get`: the fluid with this name (without module).
	pub fn find(
		&self,
		name: &str,
	) -> Option<FluidId> {
		self.fluids.iter().position(|fluid| fluid.name == name).map(FluidId)
	}

	/// The definition of a fluid of this book.
	pub fn info(
		&self,
		id: FluidId,
	) -> &FluidInfo {
		&self.fluids[id.0]
	}
}
