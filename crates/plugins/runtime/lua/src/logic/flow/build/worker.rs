//! A job run on a thread of its own while the loading screen goes on drawing: the screen asks whether it is done and takes the result when it is.

use std::thread::JoinHandle;

/// What a job slot holds at a moment.
pub enum Ready<T> {
	/// No job was started, or its result was taken already.
	Absent,
	/// The job is still running.
	Waiting,
	/// The job's result, which leaves the slot.
	Done(T),
}

/// Takes the result of the job in `slot` when it has finished, or when the screen has been up for `block_after_seconds` and the job is waited for.
pub fn take_if_ready<T: Send + 'static>(
	slot: &mut Option<Worker<T>>,
	screen_seconds: f64,
	block_after_seconds: f64,
) -> Ready<T> {
	let Some(worker) = slot.as_ref() else {
		return Ready::Absent;
	};
	if !worker.is_finished() && screen_seconds < block_after_seconds {
		return Ready::Waiting;
	}
	let worker = slot.take().expect("the slot held a job");
	Ready::Done(worker.join())
}

/// One job on one thread.
pub struct Worker<T> {
	handle: JoinHandle<T>,
}

impl<T: Send + 'static> Worker<T> {
	/// Starts `job` on a new thread called `name`.
	pub fn spawn(
		name: &str,
		job: impl FnOnce() -> T + Send + 'static,
	) -> Worker<T> {
		let handle = std::thread::Builder::new()
			.name(name.to_owned())
			.spawn(job)
			.expect("the operating system starts a thread");
		Worker {
			handle,
		}
	}

	/// Whether the job has finished.
	pub fn is_finished(&self) -> bool {
		self.handle.is_finished()
	}

	/// The job's result, waiting for it when it has not finished. A job that panicked carries its panic on.
	pub fn join(self) -> T {
		match self.handle.join() {
			Ok(result) => result,
			Err(panic) => std::panic::resume_unwind(panic),
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_job_gives_its_result_when_joined() {
		let worker = Worker::spawn("test-worker", || 6 * 7);
		assert_eq!(worker.join(), 42);
	}

	#[test]
	fn a_slot_gives_its_result_once_and_then_nothing() {
		let mut slot = Some(Worker::spawn("test-worker", || 5));
		let first = take_if_ready(&mut slot, 100.0, 10.0);
		assert!(matches!(first, Ready::Done(5)));
		assert!(matches!(take_if_ready(&mut slot, 100.0, 10.0), Ready::Absent));
	}

	#[test]
	fn a_running_job_is_waited_for_only_after_the_blocking_time() {
		let (release, hold) = std::sync::mpsc::channel::<()>();
		let mut slot = Some(Worker::spawn("test-worker", move || {
			let _ = hold.recv();
			1
		}));
		assert!(matches!(take_if_ready(&mut slot, 1.0, 10.0), Ready::Waiting));
		release.send(()).unwrap();
		assert!(matches!(take_if_ready(&mut slot, 11.0, 10.0), Ready::Done(1)));
	}

	#[test]
	fn a_finished_job_says_so() {
		let worker = Worker::spawn("test-worker", || ());
		while !worker.is_finished() {
			std::thread::yield_now();
		}
		worker.join();
	}
}
