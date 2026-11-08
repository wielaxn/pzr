//! Readers for entity scripts and UI skin scripts, above the shared script format of `pz-data`.
//!
//! - [`entities`]: entity scripts and their components, the sprite and UI configuration they carry (spec
//!   `spec/data/entity-components.md`).
//! - [`xui_skins`]: UI skins built from `xuiSkin` scripts and their imports, the style variables and the system colours
//!   (spec `spec/data/xui-skins.md`). The two import each other (a skin names entity components), which is why they
//!   share a crate.
//!
//! Both are read from the blocks `pz_data::script` hands out, with its value readers. They also look at the item
//! components and the craft recipes, which `pz-data-items` holds. The layer
//! above, `pz-content`, reads every script kind once and feeds these readers.
//!
//! The engine-side harness probe is `examples/data_entity_scripts_probe`
//! (`cargo run -p pz-data-entity-scripts --example data_entity_scripts_probe -- colors`), which writes the dump compared
//! by `tools/parity/data_colors/compare.py`.

pub mod entities;
pub mod xui_skins;
