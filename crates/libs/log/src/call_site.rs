//! One call site: its static facts and the cached answer "which outputs want this call, in this generation".

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::generation;
use crate::global;
use crate::set_mask::SetMask;
use crate::source::Source;
use crate::source_facts::SourceFacts;

const GENERATION_SHIFT: u32 = 8;
const MASK_BITS: u64 = 0xff;

/// The static that every log macro puts at its call. The check at run time is two relaxed loads (the generation and the cached
/// answer) and a compare; the filters run only when the generation changed since this site last asked.
#[derive(Debug)]
pub struct CallSite {
	source: Source,
	facts: OnceLock<SourceFacts>,
	cached: AtomicU64,
}

impl CallSite {
	/// A site that has not asked yet.
	pub const fn new(source: Source) -> CallSite {
		CallSite {
			source,
			facts: OnceLock::new(),
			cached: AtomicU64::new(0),
		}
	}

	/// The compile-time facts.
	pub fn source(&self) -> &Source {
		&self.source
	}

	/// Function, type and trait, read once.
	pub fn facts(&self) -> &SourceFacts {
		self.facts.get_or_init(|| self.source.facts())
	}

	/// The outputs that want a call at this site now.
	#[inline]
	pub fn wanted_by(&self) -> SetMask {
		let generation = u64::from(generation::current());
		let cached = self.cached.load(Ordering::Relaxed);
		if cached >> GENERATION_SHIFT == generation {
			return SetMask::from_bits((cached & MASK_BITS) as u8);
		}
		self.ask(generation)
	}

	#[cold]
	#[inline(never)]
	fn ask(&self, generation: u64) -> SetMask {
		let mask = global::decide(self);
		self.cached.store(
			generation << GENERATION_SHIFT | u64::from(mask.bits()),
			Ordering::Relaxed,
		);
		mask
	}
}
