//! Event queues: one phase sends, the next phase reads.

/// Events sent during one phase and readable during the next. `send` writes to the back; the tick loop calls
/// [`advance`](EventQueue::advance) at the phase boundary, which drops the events everyone has had a chance to
/// read and makes the back readable.
#[derive(Debug)]
pub struct EventQueue<E> {
	readable: Vec<E>,
	incoming: Vec<E>,
}

impl<E> EventQueue<E> {
	/// An empty queue.
	pub fn new() -> Self {
		EventQueue {
			readable: Vec::new(),
			incoming: Vec::new(),
		}
	}

	/// Queues an event for the next phase.
	pub fn send(&mut self, event: E) {
		self.incoming.push(event);
	}

	/// The events sent before the last [`advance`](EventQueue::advance), in the order they were sent.
	pub fn iter(&self) -> std::slice::Iter<'_, E> {
		self.readable.iter()
	}

	/// True when nothing is readable.
	pub fn is_empty(&self) -> bool {
		self.readable.is_empty()
	}

	/// Phase boundary: the events sent since the last boundary become readable, and the ones that were readable
	/// are dropped.
	pub fn advance(&mut self) {
		self.readable.clear();
		std::mem::swap(&mut self.readable, &mut self.incoming);
	}
}

impl<E> Default for EventQueue<E> {
	fn default() -> Self {
		Self::new()
	}
}
