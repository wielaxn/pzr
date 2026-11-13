//! The fluid a new item's fluid container holds (spec: sim/inventory-engine.md CR4, item-derived-properties.md C5, C5b): the fluids the
//! script lists, one picked at random when the script says so, in the amount drawn from the script's initial range.

use pz_core::WorldRng;
use pz_data_items::items::Component;

use super::{FluidBook, FluidContainer, FluidId};
use crate::logic::fluid_spawn::initial_amount_range;

/// The separator of the pieces of a `fluid` entry: `Name:ratio` or `Name:ratio:red:green:blue`.
const ENTRY_SEPARATOR: char = ':';
/// The ratio of an entry that gives none.
const DEFAULT_RATIO: f32 = 1.0;
/// The pieces of a colour.
const COLOUR_PIECES: usize = 3;

/// One `fluid` entry of a script.
#[derive(Debug, Clone, PartialEq)]
struct ListedFluid {
	name: String,
	ratio: f32,
	colour: Option<[f32; 3]>,
}

impl ListedFluid {
	fn parse(entry: &str) -> ListedFluid {
		let mut pieces = entry.split(ENTRY_SEPARATOR).map(str::trim);
		let name = pieces.next().unwrap_or_default().to_owned();
		let numbers: Vec<f32> = pieces.filter_map(|piece| piece.parse().ok()).collect();
		let ratio = numbers.first().copied().unwrap_or(DEFAULT_RATIO);
		let colour = match numbers.get(1..=COLOUR_PIECES) {
			Some(&[red, green, blue]) => Some([red, green, blue]),
			_ => None,
		};
		ListedFluid {
			name,
			ratio,
			colour,
		}
	}
}

/// Fills a new item's fluid container from the component of its script. An item whose component lists no fluid stays empty. The amount
/// drawn is the whole content; with several listed fluids that are all kept (no stock item does that) it is split by their ratios.
pub fn fill_new_item(
	container: &mut FluidContainer,
	component: &Component,
	book: &FluidBook,
	rng: &mut WorldRng,
) {
	let listed: Vec<ListedFluid> =
		component.initial_fluid_entries.iter().map(|entry| ListedFluid::parse(entry)).collect();
	if listed.is_empty() {
		return;
	}
	let chosen = choose_fluids(&listed, component, rng);
	let total = initial_amount_range(component).draw(rng);
	let ratio_sum: f32 = chosen.iter().map(|fluid| fluid.ratio).sum();
	for fluid in chosen {
		let Some(id) = book.find(&fluid.name) else {
			continue;
		};
		container.add_fluid(book, id, total * fluid.ratio / ratio_sum);
		set_colour(container, id, fluid.colour);
	}
}

/// All the listed fluids, or one of them chosen with equal chance when the script says the choice is random.
fn choose_fluids<'a>(
	listed: &'a [ListedFluid],
	component: &Component,
	rng: &mut WorldRng,
) -> Vec<&'a ListedFluid> {
	if !component.fluid_container_settings().initial_fluids_are_random {
		return listed.iter().collect();
	}
	let position = rng.below(listed.len() as u64) as usize;
	vec![&listed[position]]
}

fn set_colour(
	container: &mut FluidContainer,
	fluid: FluidId,
	colour: Option<[f32; 3]>,
) {
	if let Some(colour) = colour {
		container.set_fluid_colour(fluid, colour);
	}
}
