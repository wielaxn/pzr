//! A resource the program makes after the app is built.

/// A slot the plugin inserts empty and the program fills once the window and the GPU are open (the GPU is opened from the window the
/// first tick makes). The presentation systems run only when their slots are filled.
pub struct Late<T>(pub Option<T>);

impl<T> Default for Late<T> {
	fn default() -> Late<T> {
		Late(None)
	}
}

impl<T> Late<T> {
	/// The value. Panics when the program has not filled the slot: a system with a run condition on it is never run that early.
	pub fn get(&self) -> &T {
		self.0.as_ref().expect("the program fills the slot before the systems that use it run")
	}

	/// The value, for writing. Panics like [`Late::get`].
	pub fn get_mut(&mut self) -> &mut T {
		self.0.as_mut().expect("the program fills the slot before the systems that use it run")
	}
}
