//! The pinned build: the one build the engine is measured against (`research-lock.json`). The table is written from that file when
//! the crate is built.

/// The facts of one build that identify it: the version text, the Steam app and build id, and the jar's size and SHA-256.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pin<'a> {
	pub version: &'a str,
	pub app_id: u64,
	pub build_id: &'a str,
	pub jar_size: u64,
	pub jar_sha256: &'a str,
}

include!(concat!(env!("OUT_DIR"), "/pinned.rs"));
