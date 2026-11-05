//! Hook points: the named places in a tick where Lua callbacks will run.
//!
//! Every hook point is a sync point. Before a hook runs, the phase before it has finished (any parallel work is
//! joined) and its deferred commands are applied; Lua may then change the world immediately and read back what
//! it wrote. Commands a hook records are applied when it returns. There is no Lua here yet: a hook is a Rust
//! closure, which is also how the tests watch the tick.

use crate::context::PhaseContext;
use crate::phases::Phase;

/// A place in the tick where hooks run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HookPoint {
	/// Before the first phase of every tick.
	TickStart,
	/// Right after the given phase and the application of its commands.
	AfterPhase(Phase),
	/// After the last phase of every tick.
	TickEnd,
}

/// Offset that keeps the random streams of hooks apart from the streams of phases.
const HOOK_STREAM_BASE: u64 = 100;
/// Stream key of the end-of-tick hooks.
const TICK_END_STREAM: u64 = 200;

impl HookPoint {
	/// The number that keeps this point's worker random streams apart from every other point and phase.
	pub(crate) fn stream_key(self) -> u64 {
		match self {
			HookPoint::TickStart => 0,
			HookPoint::AfterPhase(phase) => HOOK_STREAM_BASE + phase.index() as u64,
			HookPoint::TickEnd => TICK_END_STREAM,
		}
	}
}

/// Code that runs at a hook point.
pub type Hook = Box<dyn FnMut(&mut PhaseContext<'_>)>;

/// The registered hooks. At one point they run in the order they were registered.
#[derive(Default)]
pub(crate) struct Hooks {
	registered: Vec<(HookPoint, Hook)>,
}

impl Hooks {
	pub(crate) fn register(&mut self, point: HookPoint, hook: Hook) {
		self.registered.push((point, hook));
	}

	pub(crate) fn has_any_at(&self, point: HookPoint) -> bool {
		self.registered.iter().any(|(at, _)| *at == point)
	}

	pub(crate) fn run_at(&mut self, point: HookPoint, ctx: &mut PhaseContext<'_>) {
		for (at, hook) in &mut self.registered {
			if *at == point {
				hook(ctx);
			}
		}
	}
}
