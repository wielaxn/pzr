//! The pure rules of the stock options plugin.
//!
//! - [`file_io`]: reading a file that may be missing, and writing one atomically.
//! - [`key_file`]: the format of the stock's key bindings file.
//! - [`value_reader`]: the typed reads of a client option's value text.
//! - [`overrides`]: the `option.NAME=VALUE` command-line pairs.
//! - [`load`]: the three files and the overrides to the options a run starts with.
//! - [`stock_names`]: every name the stock owns, for the one-source-of-truth test.
//! - [`listing`]: the text `pzr settings list` prints for the stock options.

pub mod debug_option_files;
pub mod debug_option_table;
pub mod file_io;
pub mod key_file;
pub mod listing;
pub mod load;
pub mod names;
pub mod overrides;
pub mod stock_binding_names;
pub mod stock_names;
pub mod value_reader;
