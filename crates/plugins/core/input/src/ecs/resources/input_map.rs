//! The bindings: which physical input drives which action.

use std::collections::{BTreeMap, BTreeSet};

use crate::types::action::Action;
use crate::types::mapping::{AxisPairBinding, ChordMapping, MappingDetails};
use crate::types::physical_key::PhysicalKey;

/// All bindings. The maps are ordered, so the systems that walk them give the same answer on every run.
#[derive(Debug, Default)]
pub struct ResourceInputMap {
	pub single_action_map: BTreeMap<PhysicalKey, Action>,
	pub chord_action_map: BTreeMap<u64, ChordMapping>,
	pub axis_action_map: BTreeMap<PhysicalKey, Action>,
	pub axis_pair_map: BTreeMap<Action, AxisPairBinding>,
	pub keys_in_chords: BTreeSet<PhysicalKey>,
	pub tap_action_map: BTreeMap<PhysicalKey, MappingDetails>,
	pub hold_action_map: BTreeMap<PhysicalKey, MappingDetails>,
	pub double_tap_action_map: BTreeMap<PhysicalKey, MappingDetails>,
}
