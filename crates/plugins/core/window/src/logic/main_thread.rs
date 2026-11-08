//! A value that only the thread that made it may touch, held in a resource.
//!
//! The window library's handles must stay on the thread that started it (the main thread). A resource has to be `Send + Sync`, so the
//! handles are wrapped here and every access checks the thread.

// The only unsafe code of this file: the two marker impls, with the reason at each.
#![allow(unsafe_code)]

use std::thread::{self, ThreadId};

/// A value tied to the thread that made it.
pub struct MainThread<T> {
	value: T,
	owner: ThreadId,
}

// SAFETY: the value is never touched from another thread: `get`, `get_mut` and the drop check the owner and stop the program if it is
// another one, so moving or sharing the wrapper between threads cannot reach the value.
unsafe impl<T> Send for MainThread<T> {}
// SAFETY: see the `Send` impl above; a shared reference gives no access either, except through `get` on the owner thread.
unsafe impl<T> Sync for MainThread<T> {}

impl<T> MainThread<T> {
	/// Wraps a value; the calling thread becomes its owner.
	pub fn new(value: T) -> MainThread<T> {
		MainThread {
			value,
			owner: thread::current().id(),
		}
	}

	/// The value, for the owner thread only.
	pub fn get(&self) -> &T {
		self.check_owner();
		&self.value
	}

	/// The value, mutably, for the owner thread only.
	pub fn get_mut(&mut self) -> &mut T {
		self.check_owner();
		&mut self.value
	}

	fn check_owner(&self) {
		assert_eq!(
			thread::current().id(),
			self.owner,
			"the window library's handles may only be used on the thread that started it"
		);
	}
}

impl<T> Drop for MainThread<T> {
	fn drop(&mut self) {
		if !thread::panicking() {
			self.check_owner();
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_owner_thread_reaches_the_value() {
		let mut cell = MainThread::new(5);
		*cell.get_mut() += 1;
		assert_eq!(*cell.get(), 6);
	}

	#[test]
	fn another_thread_is_refused() {
		let cell = MainThread::new(5);
		let outcome = thread::scope(|scope| scope.spawn(|| *cell.get()).join());
		assert!(outcome.is_err());
	}
}
