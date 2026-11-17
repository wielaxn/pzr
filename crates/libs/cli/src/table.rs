//! The table of the stock's arguments (`spec/ui/command-line-args.tsv`, rows with a fate `stock` or `stock-noop`), in the order the stock
//! tests them: the first row that matches a word decides (spec CL10: a word with `safemode` in it is the safe-mode switch even when it also
//! holds `-debugtranslation`).
//!
//! One extension stands beside the rows: our server accepts `-debug` (spec CL15, DB90; deviation D234).

use crate::word::{Effect, Form, Program, Programs, Setting, ValueCheck, Word};

const fn word(
	spelling: &'static str,
	form: Form,
	programs: Programs,
	effect: Effect,
	check: ValueCheck,
	value_hint: &'static str,
	summary: &'static str,
) -> Word {
	Word {
		spelling,
		form,
		programs,
		effect,
		check,
		value_hint,
		summary,
	}
}

use Effect::{Applied, NotImplemented, Silent};
use Form::{Contains, Exact, NextWord, Prefix};
use Programs::{Both, Client, Server};
use ValueCheck::{AccountName, Address, Port, Switch, Text};

/// The stock's spellings, the client's 19 and the server's 21 together (33 distinct, seven in both).
#[rustfmt::skip]
pub const STOCK_WORDS: &[Word] = &[
	word("-cachedir=", Prefix, Both, Applied(Setting::CacheFolder), ValueCheck::None, "<path>", "the folder every file of the run lives in"),
	word("-console_dot_txt_size_kb=", Prefix, Both, NotImplemented, ValueCheck::None, "<kB>", "size limit of the console file"),
	word("-useTimeStampedLogFileNames=", Prefix, Both, NotImplemented, ValueCheck::None, "<bool>", "false drops the time stamp from the log file names"),
	word("-debugLogFile=", Prefix, Both, NotImplemented, ValueCheck::None, "<prefix>", "prefix of the log file names"),
	word("safemode", Contains, Client, NotImplemented, ValueCheck::None, "", "safe mode: no off-screen buffers"),
	word("-nosound", Exact, Client, Applied(Setting::NoSound), ValueCheck::None, "", "start without a sound system"),
	word("-aitest", Exact, Client, NotImplemented, ValueCheck::None, "", "every player acts as a non-player character"),
	word("-novoip", Exact, Client, NotImplemented, ValueCheck::None, "", "voice chat off"),
	word("-coop", Exact, Server, NotImplemented, ValueCheck::None, "", "run as the slave of a hosting client"),
	word("-anti-cheats", Exact, Both, NotImplemented, ValueCheck::None, "", "anti-cheat checks"),
	word("-debug", Exact, Client, Applied(Setting::Debug), ValueCheck::None, "", "debug mode"),
	word("-imguidebugviewports", Exact, Client, Applied(Setting::Debug), ValueCheck::None, "", "debug mode, developer windows may leave the window"),
	word("-imgui", Exact, Client, Applied(Setting::Debug), ValueCheck::None, "", "debug mode and the developer layer"),
	word("-debuglog=", Prefix, Both, NotImplemented, ValueCheck::None, "<list>", "categories that log at the debug level"),
	word("-disablelog=", Prefix, Server, NotImplemented, ValueCheck::None, "<list>", "categories that log nothing"),
	word("+connect", NextWord, Client, Applied(Setting::ConnectAddress), ValueCheck::None, "<ip:port>", "join this server as soon as the menu shows"),
	word("+password", NextWord, Client, Applied(Setting::Password), ValueCheck::None, "<text>", "password of +connect"),
	word("-debugtranslation", Contains, Client, NotImplemented, ValueCheck::None, "", "write missing translations to a file"),
	word("-modfolders", NextWord, Client, NotImplemented, ValueCheck::None, "<list>", "order in which the mod folders are searched"),
	word("-debugcfg=", Prefix, Client, NotImplemented, ValueCheck::None, "<path>", "log configuration file of debug mode"),
	word("-servername", NextWord, Server, Applied(Setting::ServerName), Text, "<name>", "the server's name, which names its files"),
	word("-adminusername", NextWord, Server, NotImplemented, AccountName, "<name>", "name of the administrator account"),
	word("-adminpassword", NextWord, Server, NotImplemented, Text, "<text>", "password of the administrator account"),
	word("-ip", NextWord, Server, Applied(Setting::BindAddress), Address, "<a.b.c.d>", "the address the socket binds to"),
	word("-port", NextWord, Server, Applied(Setting::Port), Port, "<n>", "the main UDP port (0 picks a free one)"),
	word("-udpport", NextWord, Server, NotImplemented, Port, "<n>", "the second UDP port"),
	word("-steamvac", NextWord, Server, NotImplemented, Switch, "<true|false>", "the Steam anti-cheat option"),
	word("-gui", Exact, Server, NotImplemented, ValueCheck::None, "", "the server's own window"),
	word("-seed=", Prefix, Server, NotImplemented, ValueCheck::None, "<text>", "the world generator's seed"),
	word("-no-worldgen", Exact, Server, NotImplemented, ValueCheck::None, "", "chunks without the world generator's passes"),
	word("-no-foraging", Exact, Server, NotImplemented, ValueCheck::None, "", "chunks without the foraging pass"),
	word("-no-attachment", Exact, Server, NotImplemented, ValueCheck::None, "", "chunks without the attachment pass"),
	word("-nosteam", Exact, Both, Silent, ValueCheck::None, "", "no Steam layer (accepted; there is none)"),
];

/// What our programs take beyond the stock's table.
#[rustfmt::skip]
pub const EXTENSION_WORDS: &[Word] = &[
	// pzr:ext D234 the server takes the client's -debug word; the stock server has no such word (debug mode is a Java property there)
	word("-debug", Exact, Server, Applied(Setting::Debug), ValueCheck::None, "", "debug mode (ours)"),
];

/// The rows of the stock's table that `program` reads, in testing order.
pub fn stock_words(program: Program) -> impl Iterator<Item = &'static Word> {
	STOCK_WORDS
		.iter()
		.filter(move |word| word.programs.includes(program))
}

/// The row for `word`: the stock's first, then the extensions.
pub fn find(program: Program, word: &str) -> Option<&'static Word> {
	stock_words(program)
		.chain(
			EXTENSION_WORDS
				.iter()
				.filter(|extra| extra.programs.includes(program)),
		)
		.find(|row| row.matches(word))
}
