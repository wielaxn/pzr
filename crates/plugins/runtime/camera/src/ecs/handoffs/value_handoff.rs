//! The macro that makes a handoff holding one value.

/// A handoff that holds one value, empty until the system that makes it has run and cleared at the end of the frame.
macro_rules! value_handoff {
	($(#[$doc:meta])* $name:ident, $item:ty) => {
		$(#[$doc])*
		#[derive(Default)]
		pub struct $name(pub Option<$item>);

		impl pz_entities::Handoff for $name {
			fn clear(&mut self) {
				self.0 = None;
			}
		}

		impl $name {
			/// The value; a system reads it only after the system that makes it has run.
			pub fn value(&self) -> &$item {
				self.0.as_ref().expect("the system that makes this value has run")
			}
		}
	};
}

pub(crate) use value_handoff;
