//! Local paths for probes: the repository root and the oracle install named in `.local/config.toml`.
//!
//! The one implementation is in `pz-core` (`local_config`); this module keeps the path probes and tests already use.

pub use pz_core::local_config::{oracle_install, repo_root};
