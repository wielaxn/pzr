//! Our own interface library: the Lua widget set `pzr.ui` that the debug tools and the fallback menu are built from (spec/ui/debug-framework.md
//! section A, task DBG-A1a). The library is real `.lua` files of a module folder (`lua/modules/ui/`); this crate reads the folder and runs the files in
//! a client's Lua VM. Nothing is embedded: the shipped-files loader of the module system (spec/mods/pzr-layout.md PM1.9, task PZR-MODS-5) replaces
//! the plain folder read here.
//!
//! The library draws through the elements of the client's interface tree and takes input through their callbacks, so it needs no file of the
//! install: the built-in font of `pz-assets` stands in for the install's fonts.

pub mod logic;

pub use logic::bundled::bundled_module_folder;
pub use logic::install::{KitError, LoadedModule, install};
pub use logic::manifest::{ModuleManifest, read_manifest};
