//! Rust port of eldritch engine (C++) by its author, Apache-2.0. Throwaway spike, not the core.
//!
//! A bundle is a tuple of components spawned together.

use std::mem::ManuallyDrop;

use super::registry::{Component, TypeInfo};

/// A set of components spawned together. Implemented for tuples of components.
pub trait Bundle: Send + 'static {
	/// The field types in field order.
	fn infos() -> Vec<TypeInfo>;
	/// Hands each field to `put` as (field index, pointer to the field). The fields are moved out: the
	/// receiver must copy them (or drop them in place) exactly once.
	fn take<Put: FnMut(usize, *const u8)>(self, put: Put);
}

macro_rules! tuple_bundle {
	($($T:ident),+) => {
		impl<$($T: Component),+> Bundle for ($($T,)+) {
			fn infos() -> Vec<TypeInfo> {
				vec![$(TypeInfo::of::<$T>()),+]
			}
			#[allow(non_snake_case)]
			fn take<Put: FnMut(usize, *const u8)>(self, mut put: Put) {
				let ($($T,)+) = self;
				let mut i = 0;
				$(
					let $T = ManuallyDrop::new($T);
					put(i, (&raw const *$T).cast());
					i += 1;
				)+
				let _ = i;
			}
		}
	};
}

tuple_bundle!(A);
tuple_bundle!(A, B);
tuple_bundle!(A, B, C);
tuple_bundle!(A, B, C, D);
tuple_bundle!(A, B, C, D, E);
tuple_bundle!(A, B, C, D, E, F);
tuple_bundle!(A, B, C, D, E, F, G);
tuple_bundle!(A, B, C, D, E, F, G, H);
tuple_bundle!(A, B, C, D, E, F, G, H, I);
tuple_bundle!(A, B, C, D, E, F, G, H, I, J);
