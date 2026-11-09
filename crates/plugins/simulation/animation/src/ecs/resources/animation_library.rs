//! The animation data of every kind of actor, by the name of its animation set.

use std::collections::HashMap;

use super::kind_animation::KindAnimation;

/// The kinds of actor the app animates. The host fills it from the install (`load_animation_library`); with nothing in it no actor
/// is animated.
#[derive(Debug, Default)]
pub struct AnimationLibrary {
	kinds: HashMap<String, KindAnimation>,
}

impl AnimationLibrary {
	/// Adds a kind under the name its actors carry in `AnimationKind` (compared ignoring case).
	pub fn add(
		&mut self,
		name: &str,
		kind: KindAnimation,
	) {
		self.kinds.insert(name.to_ascii_lowercase(), kind);
	}

	pub fn kind(
		&self,
		name: &str,
	) -> Option<&KindAnimation> {
		self.kinds.get(&name.to_ascii_lowercase())
	}

	pub fn is_empty(&self) -> bool {
		self.kinds.is_empty()
	}
}
