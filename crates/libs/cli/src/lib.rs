//! The stock layer of the command line (spec `spec/ui/command-line.md` CL1 to CL8, CL10 to CL27, CL50 to CL57; plan `docs/plans/cli.md`).
//!
//! The words of the command line up to the first bare word `pzr` (one that is not the value of a value word, so `-servername pzr` names a server `pzr`) belong to this layer. It understands exactly the stock's arguments for the
//! program (client or server), in the stock's spelling, from one table ([`table`]): an unknown word is one notice and the start goes on,
//! a server's bad value ends the start, a word the engine does not implement yet is recognised and says so. The word `pzr` and
//! everything after it is handed back untouched for the holder, the command tree of our own commands and options that each program owns (D243).
//!
//! - [`parse`]: reads the words, returns [`CommandLine`].
//! - [`table`]: the rows, one per stock spelling; the test `tests/table_matches_spec.rs` keeps them equal to `spec/ui/command-line-args.tsv`.
//! - [`help_text`]: the stock's table as `--help` prints it.
//! - [`write_notices`]: the lines the layer asks the program to write.
//! - [`working_folder_install`]: the install folder, when the program starts inside one.

mod command_line;
mod help;
mod install;
mod notices;
mod parse;
mod stock_args;
pub mod table;
mod value_rules;
mod word;

pub use command_line::{CommandLine, Request};
pub use help::help_text;
pub use install::working_folder_install;
pub use notices::write_notices;
pub use parse::parse;
pub use stock_args::StockArgs;
pub use value_rules::{DEFAULT_PORT, resolve_cache_folder};
pub use word::{Effect, Form, Program, Programs, Setting, ValueCheck, Word};

/// The word that ends the stock layer and starts the holder.
pub const HOLDER_WORD: &str = "pzr";
