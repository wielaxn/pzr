//! The allocator type of a build, picked by the Cargo features. The program that owns the process installs it as its
//! `#[global_allocator]` (the client does, `pz_client::ALLOCATOR`); the counting allocator of the probes forwards to it.

// pzr:dev D415 the allocator is chosen by Cargo feature: the C library's by default, or jemalloc, mimalloc or rpmalloc; the stock has none of this (memory is the Java heap)
#[cfg(any(
	all(feature = "jemalloc-decay", feature = "jemalloc-nodecay"),
	all(feature = "jemalloc", feature = "mimalloc"),
	all(feature = "jemalloc", feature = "rpmalloc"),
	all(feature = "mimalloc", feature = "rpmalloc"),
	all(feature = "glibc-trim", feature = "jemalloc"),
	all(feature = "glibc-tuned", feature = "jemalloc"),
	all(feature = "glibc-tuned", feature = "mimalloc"),
	all(feature = "glibc-tuned", feature = "rpmalloc"),
	all(feature = "glibc-trim", feature = "mimalloc"),
	all(feature = "glibc-trim", feature = "rpmalloc"),
))]
compile_error!(
	"pz-allocator: choose at most one of the features jemalloc, mimalloc, rpmalloc, glibc-trim and glibc-tuned, and not jemalloc-decay with jemalloc-nodecay (the client turns jemalloc on by default: use --no-default-features to choose another); glibc-trim and glibc-tuned may be combined"
);

#[cfg(all(feature = "jemalloc", not(target_env = "msvc")))]
mod picked {
	/// The allocator of this build.
	pub type Chosen = tikv_jemallocator::Jemalloc;
	/// The value to install.
	pub const CHOSEN: Chosen = tikv_jemallocator::Jemalloc;
	pub const NAME: &str = match (
		cfg!(feature = "jemalloc-decay"),
		cfg!(feature = "jemalloc-nodecay"),
		cfg!(feature = "jemalloc-purge"),
	) {
		(false, false, false) => "jemalloc",
		(true, _, false) => "jemalloc-decay",
		(false, true, false) => "jemalloc-nodecay",
		(false, false, true) => "jemalloc-purge",
		(true, _, true) => "jemalloc-decay-purge",
		(false, true, true) => "jemalloc-nodecay-purge",
	};
}

#[cfg(feature = "mimalloc")]
mod picked {
	/// The allocator of this build.
	pub type Chosen = mimalloc::MiMalloc;
	/// The value to install.
	pub const CHOSEN: Chosen = mimalloc::MiMalloc;
	pub const NAME: &str = "mimalloc";
}

#[cfg(feature = "rpmalloc")]
mod picked {
	/// The allocator of this build.
	pub type Chosen = rpmalloc::RpMalloc;
	/// The value to install.
	pub const CHOSEN: Chosen = rpmalloc::RpMalloc;
	pub const NAME: &str = "rpmalloc";
}

#[cfg(any(feature = "glibc-trim", feature = "glibc-tuned"))]
mod picked {
	/// The allocator of this build.
	pub type Chosen = std::alloc::System;
	/// The value to install.
	pub const CHOSEN: Chosen = std::alloc::System;
	pub const NAME: &str = match (cfg!(feature = "glibc-tuned"), cfg!(feature = "glibc-trim")) {
		(true, true) => "glibc-tuned-trim",
		(true, false) => "glibc-tuned",
		_ => "glibc-trim",
	};
}

#[cfg(not(any(
	all(feature = "jemalloc", not(target_env = "msvc")),
	feature = "mimalloc",
	feature = "rpmalloc",
	feature = "glibc-trim",
	feature = "glibc-tuned"
)))]
mod picked {
	/// The allocator of this build.
	pub type Chosen = std::alloc::System;
	/// The value to install.
	pub const CHOSEN: Chosen = std::alloc::System;
	pub const NAME: &str = if cfg!(target_env = "msvc") {
		"system"
	} else {
		"glibc"
	};
}

pub use picked::{CHOSEN, Chosen, NAME};
