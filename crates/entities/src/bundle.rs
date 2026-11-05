//! Typed sets of components that are spawned together.
//!
//! A bundle is a tuple of up to [`MAX_BUNDLE_COMPONENTS`] components, each of a different type:
//! `(Position { .. }, Health { .. })`. `spawn` adds the entity's kind to it, so callers never write the kind
//! components themselves. The storage library's own bundle type stays out of every signature callers can see.

use crate::kind::{Kind, KindTag};
use crate::store::Component;

/// The most components one bundle holds. The storage library takes 15 per spawn; the kind uses two.
pub const MAX_BUNDLE_COMPONENTS: usize = 13;

pub(crate) mod sealed {
	use crate::kind::Kind;

	/// Turns a caller's tuple into the storage library's bundle with the kind components added.
	pub trait IntoStorage {
		type Parts<K: Kind>: hecs::DynamicBundle;
		fn into_storage<K: Kind>(self) -> Self::Parts<K>;
	}
}

/// A tuple of components that can be spawned together. Implemented for tuples only.
pub trait Bundle: sealed::IntoStorage {}

impl<T: sealed::IntoStorage> Bundle for T {}

macro_rules! bundle_for_tuple {
    ($($component:ident),*) => {
        impl<$($component: Component),*> sealed::IntoStorage for ($($component,)*) {
            type Parts<K: Kind> = (KindTag, K, $($component,)*);

            #[allow(non_snake_case)]
            fn into_storage<K: Kind>(self) -> Self::Parts<K> {
                let ($($component,)*) = self;
                (KindTag(K::KIND), K::default(), $($component,)*)
            }
        }
    };
}

macro_rules! bundles_for_tuples {
    () => {
        bundle_for_tuple!();
    };
    ($head:ident $(, $tail:ident)*) => {
        bundle_for_tuple!($head $(, $tail)*);
        bundles_for_tuples!($($tail),*);
    };
}

bundles_for_tuples!(A, B, C, D, E, F, G, H, I, J, K1, L, M);
