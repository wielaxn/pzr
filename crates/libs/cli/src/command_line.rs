//! The result of reading a command line.

use crate::stock_args::StockArgs;

/// What a convenience word of ours asks for (spec CL53): the stock has neither word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
	Help,
	Version,
}

/// A command line split into the stock layer's result and the holder's words.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommandLine {
	pub stock: StockArgs,
	/// The lines to write, in argument order: unknown words and words that are not implemented yet (spec CL3, CL52).
	pub notices: Vec<String>,
	/// A bad value of the server's: the line to write before the process ends at once (spec CL5). Nothing after it was read.
	pub error: Option<String>,
	/// `--help` or `--version` in front of the holder.
	pub request: Option<Request>,
	/// Whether the word `pzr` stood in the line.
	pub has_holder: bool,
	/// The words after `pzr`, for the holder's own parser.
	pub holder_words: Vec<String>,
}
