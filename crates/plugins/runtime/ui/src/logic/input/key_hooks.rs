//! The key hooks of the root elements that asked for key events (spec/ui/input.md I21).

use super::callbacks::names;
use super::routing::Routing;

/// What happened to a key, as the hooks are named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyEdge {
	/// Down now, not at the previous sample.
	Pressed,
	/// Down at both samples.
	Held,
	/// Not down now, down at the previous sample.
	Released,
}

impl KeyEdge {
	fn hook(self) -> &'static str {
		match self {
			KeyEdge::Pressed => names::KEY_PRESS,
			KeyEdge::Held => names::KEY_REPEAT,
			KeyEdge::Released => names::KEY_RELEASE,
		}
	}
}

/// Asks the visible root elements that want key events, front to back, for the hook of the edge and then `isKeyConsumed`. Children of roots
/// are not visited. The first element that answers true consumes the key and ends the walk; returns whether one did.
pub fn offer_key(
	routing: &Routing<'_>,
	edge: KeyEdge,
	code: u16,
) -> bool {
	let roots = routing.tree.borrow().roots().to_vec();
	let argument = [f64::from(code)];
	for &root in roots.iter().rev() {
		let wants = routing.tree.borrow().get(root).is_some_and(|e| e.visible && e.want_key_events);
		if !wants {
			continue;
		}
		routing.callbacks.call(root, edge.hook(), &argument);
		if routing.callbacks.call(root, names::KEY_CONSUMED, &argument).is_true() {
			return true;
		}
	}
	false
}
