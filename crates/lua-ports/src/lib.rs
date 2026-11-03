//! Rust ports of built-in gameplay Lua (Track P, `origin: ported`; roadmap step 6.5). Each port replaces one shipped
//! Lua function by name, can be switched off at run time so the shipped Lua runs instead, and is checked against that
//! Lua differentially. Nothing outside this crate depends on how a port is written; the release gate can replace or
//! drop the whole crate. UI Lua is never ported.
