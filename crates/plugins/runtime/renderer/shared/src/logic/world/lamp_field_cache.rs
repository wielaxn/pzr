//! The light the lamps and lit rooms of a level gave the squares of an area, kept from one recomputation of the light to the next while nothing
//! they depend on has changed (`spec/render/lighting-sources.md` LT1 to LT6; the work is the lamps' fall-off along clear lines).

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use pz_light::{Light, LightArea, LightSource};
use pz_world::Level;

use crate::fast_hash::FastMap;

/// What a kept field was made from: the same inputs give the same field.
#[derive(Debug, Clone, PartialEq)]
pub struct LampFieldKey {
	pub area: LightArea,
	/// The squares the field is made for.
	pub lit: LightArea,
	/// Which light facts of the chunks under the area the field read: the kept facts of a chunk are one allocation until the chunk changes.
	pub chunk_facts: Vec<usize>,
	/// The lamps that shine as sources of their own, the other sources, and the rooms that are lit.
	pub switched: Vec<LightSource>,
	pub plain: Vec<LightSource>,
	pub lit_rooms: BTreeSet<i64>,
}

/// The light of the plain sources and of the lamps and lit rooms, on each square of `lit`.
#[derive(Debug, Clone)]
pub struct LampField {
	pub source_light: Vec<Light>,
	pub room_light: Vec<Light>,
}

struct Kept {
	key: LampFieldKey,
	field: Arc<LampField>,
}

/// One kept field per level.
#[derive(Default)]
pub struct LampFieldCache {
	levels: Mutex<FastMap<Level, Kept>>,
}

impl LampFieldCache {
	/// The field kept for `level` when it was made from `key`.
	pub fn kept(
		&self,
		level: Level,
		key: &LampFieldKey,
	) -> Option<Arc<LampField>> {
		let levels = self.levels.lock().expect("one picture at a time");
		levels.get(&level).filter(|kept| &kept.key == key).map(|kept| kept.field.clone())
	}

	/// Keeps `field` for `level`, replacing the older one.
	pub fn keep(
		&self,
		level: Level,
		key: LampFieldKey,
		field: Arc<LampField>,
	) {
		self.levels.lock().expect("one picture at a time").insert(
			level,
			Kept {
				key,
				field,
			},
		);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn key(lamp_x: i32) -> LampFieldKey {
		LampFieldKey {
			area: LightArea::new((0, 0), (8, 8)),
			lit: LightArea::new((1, 1), (7, 7)),
			chunk_facts: vec![1, 2],
			switched: vec![LightSource::of_tile((lamp_x, 3), [255, 255, 255], 6)],
			plain: Vec::new(),
			lit_rooms: BTreeSet::new(),
		}
	}

	#[test]
	fn a_field_is_kept_for_the_same_inputs_and_not_for_others() {
		let cache = LampFieldCache::default();
		let field = Arc::new(LampField {
			source_light: vec![Light::FULL],
			room_light: Vec::new(),
		});
		assert!(cache.kept(0, &key(3)).is_none());
		cache.keep(0, key(3), field.clone());
		assert!(Arc::ptr_eq(&cache.kept(0, &key(3)).expect("kept"), &field));
		assert!(cache.kept(0, &key(4)).is_none(), "another lamp");
		assert!(cache.kept(1, &key(3)).is_none(), "another level");
	}
}
