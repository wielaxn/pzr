//! A set that sprites with the same content share: one copy in memory, a private copy when a sprite changes its own.

use std::ops::{Deref, DerefMut};
use std::sync::Arc;

/// A value kept behind a shared pointer. Reading goes through to the value; changing it first makes the sprite's own copy when others still
/// share it, so a change never reaches another sprite.
#[derive(Debug, Default, PartialEq, Eq, Hash)]
pub struct Shared<T>(Arc<T>);

impl<T> Clone for Shared<T> {
	/// Another handle to the same copy.
	fn clone(&self) -> Self {
		Shared(Arc::clone(&self.0))
	}
}

impl<T> Deref for Shared<T> {
	type Target = T;

	fn deref(&self) -> &T {
		&self.0
	}
}

impl<T: Clone> DerefMut for Shared<T> {
	fn deref_mut(&mut self) -> &mut T {
		Arc::make_mut(&mut self.0)
	}
}

impl<T: FromIterator<A>, A> FromIterator<A> for Shared<T> {
	fn from_iter<I: IntoIterator<Item = A>>(items: I) -> Self {
		Shared(Arc::new(items.into_iter().collect()))
	}
}

impl<T> Shared<T> {
	/// Whether both handles point at the same copy.
	pub fn is_same_copy(&self, other: &Shared<T>) -> bool {
		Arc::ptr_eq(&self.0, &other.0)
	}
}
