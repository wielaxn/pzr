//! The fluid definitions a container needs to blend and colour its contents, found by id or by name.

use pz_data_items::fluids::{BlendFilter, FluidCatalog, POISON_EFFECTS};

/// How many drinking values a fluid has.
pub const PROPERTY_COUNT: usize = 14;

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
	/// The per-litre drinking values in the data's own units, in the order of the data's property keys (fluids.md F6).
	pub properties: [f32; PROPERTY_COUNT],
	/// The level of the fluid's poison effect: 0 none, 1 to 4 mild to extreme, 100 deadly (fluids.md F8).
	pub poison_level: u32,
	/// Whether any drinking value differs from 0 (fluids.md F7).
	pub has_properties: bool,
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
				properties: definition.properties,
				poison_level: POISON_EFFECTS[definition.poison_effect].1,
				has_properties: definition.has_properties(),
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
