//! Readers for the script kinds and files that describe characters, above the shared formats of `pz-data`.
//!
//! - [`character_definitions`]: trait and profession definitions (spec `spec/data/character-definitions.md`).
//! - [`timed_actions`]: timed action scripts, the animation, sound and effort settings of crafting actions (spec
//!   `spec/data/timed-actions.md`).
//! - [`ragdolls`]: ragdoll and physics hit reaction scripts as the physics lists they fill (spec
//!   `spec/data/ragdolls.md`).
//! - [`animsets`]: animation set and action group XML with its inheritance (spec `spec/data/anim-sets.md`), read with
//!   the small XML reader of `pz_data::xml`.
//!
//! The script kinds are read from the blocks `pz_data::script` hands out, with its value readers. The layer above,
//! `pz-content`, reads every script kind once and feeds these readers.
//!
//! The engine-side harness probe is `examples/data_characters_probe`
//! (`cargo run -p pz-data-characters --example data_characters_probe -- animsets|xml-inherit`), which writes the dump
//! compared by `tools/parity/xml_inherit/compare.py`.

pub mod animsets;
pub mod character_definitions;
pub mod ragdolls;
pub mod timed_actions;
