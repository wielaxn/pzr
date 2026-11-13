//! A transition entry found for a pair of nodes (animation-state AS30).

use pz_data_characters::animsets::NodeTransition;

/// The entry of the node that gives way that names the node that came up. Both nodes keep it until they are removed: the node that came
/// up as its entry in (its rise time, AS31), the node that gave way as its entry out (its fall time, AS33).
#[derive(Debug, Clone, PartialEq)]
pub struct FoundEntry {
	pub transition: NodeTransition,
	/// The node that gives way, whose list the entry is from: its animation state and its place in the state's node list.
	pub source_state: String,
	pub source_node: usize,
}
