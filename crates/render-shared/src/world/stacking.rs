//! Objects that stand on a table are drawn higher (spec `spec/render/objects.md` P2, ledger `render.objects.stack.001`).

use super::tile_facts::StackFacts;

/// Height offsets of the objects of one square, in list order (objects.md P2).
///
/// The offset `h` is in 96ths of a level; the object's sprites are drawn `2 h` pixels higher.
pub fn height_offsets(objects: &[StackFacts]) -> Vec<i32> {
	let mut table: Option<TableBelow> = None;
	let mut offsets = Vec::with_capacity(objects.len());
	for facts in objects {
		let offset = offset_on(table, facts);
		offsets.push(offset);
		if facts.is_table {
			table = Some(TableBelow {
				offset,
				surface: facts.surface,
			});
		}
	}
	offsets
}

/// The latest table of the square before an object: its own offset and its `Surface`.
#[derive(Clone, Copy)]
struct TableBelow {
	offset: i32,
	surface: i32,
}

/// An object can stand on something when it is a table that is not a counter top, or a table top.
fn is_stackable(facts: &StackFacts) -> bool {
	(facts.is_table && !facts.is_counter_top) || facts.is_table_top
}

/// Only an object with `IsSurfaceOffset` sinks by its own `Surface`.
fn own_surface(facts: &StackFacts) -> i32 {
	if facts.is_surface_offset {
		facts.surface
	} else {
		0
	}
}

fn offset_on(table: Option<TableBelow>, facts: &StackFacts) -> i32 {
	if !is_stackable(facts) {
		return 0;
	}
	match table {
		Some(below) => below.offset + below.surface - own_surface(facts),
		None => -own_surface(facts),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn table(surface: i32) -> StackFacts {
		StackFacts {
			is_table: true,
			surface,
			..StackFacts::default()
		}
	}

	fn counter(surface: i32) -> StackFacts {
		StackFacts {
			is_counter_top: true,
			..table(surface)
		}
	}

	fn thing_on_tables(surface: i32) -> StackFacts {
		StackFacts {
			is_table_top: true,
			is_surface_offset: true,
			surface,
			..StackFacts::default()
		}
	}

	#[test]
	fn a_phone_of_34_on_a_nightstand_of_35_is_lifted_by_one() {
		assert_eq!(height_offsets(&[table(35), thing_on_tables(34)]), [0, 1]);
	}

	#[test]
	fn a_television_of_15_on_a_low_table_of_18_is_lifted_by_three() {
		assert_eq!(height_offsets(&[table(18), thing_on_tables(15)]), [0, 3]);
	}

	#[test]
	fn a_plant_of_34_on_a_round_table_of_27_sinks_by_seven() {
		assert_eq!(height_offsets(&[table(27), thing_on_tables(34)]), [0, -7]);
	}

	#[test]
	fn an_object_with_a_surface_offset_and_no_table_sinks_by_its_surface() {
		assert_eq!(height_offsets(&[thing_on_tables(16)]), [-16]);
	}

	#[test]
	fn a_counter_top_is_a_table_for_what_comes_after_but_is_not_lifted() {
		let stove = thing_on_tables(32);
		assert_eq!(height_offsets(&[counter(36), stove]), [0, 4]);
	}

	#[test]
	fn two_tables_in_one_square_chain_their_surfaces() {
		let upper = StackFacts {
			is_table_top: true,
			..table(10)
		};
		assert_eq!(
			height_offsets(&[table(20), upper, thing_on_tables(5)]),
			[0, 20, 25]
		);
	}

	#[test]
	fn objects_that_cannot_stand_on_things_stay_at_zero() {
		let plain = StackFacts {
			surface: 30,
			..StackFacts::default()
		};
		assert_eq!(height_offsets(&[table(35), plain]), [0, 0]);
	}
}
