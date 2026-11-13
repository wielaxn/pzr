//! The only module of the crate that calls into the install's Bink runtime, and so the only one with `unsafe`.
//!
//! Everything outside this module sees safe methods. Why the calls are sound, once, for the whole module:
//!
//! 1. **The function pointers are real.** [`RawFunctions`] holds pointers looked up by name in the library it keeps open, with the
//!    signatures of the public Bink documents (spec/ui/video.md VD4).
//! 2. **Pointers we pass are valid for the call.** Every pointer argument points at a `CString` or a buffer that lives past the call
//!    and is at least as large as what the library writes into it (checked before the call).
//! 3. **Handles come from the library.** A handle is an address `BinkOpen` gave us, wrapped in [`BinkVideo`]; it is closed once, when the wrapper
//!    is dropped.
//! 4. **One thread per handle.** [`BinkVideo`] is not `Send`: the worker thread opens, uses and closes each one.

mod bink_video;
mod block_info;
mod raw_functions;

pub use bink_video::{BinkLibrary, BinkVideo};
pub use block_info::BlockInfo;
pub use raw_functions::{LoadError, RawFunctions};
