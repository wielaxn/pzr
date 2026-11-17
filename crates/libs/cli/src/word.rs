//! One row of the table: a stock spelling, how it is written, what our programs do with it.

/// The program a command line is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Program {
	Client,
	Server,
}

/// How a spelling is matched against a word of the command line (spec CL2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
	/// The whole word, no value (`-nosound`).
	Exact,
	/// The word starts with the spelling and the rest is the value (`-cachedir=<path>`).
	Prefix,
	/// The word is the spelling and the next word, whatever it is, is the value (`-servername <name>`).
	NextWord,
	/// Any word that contains the spelling (`safemode`).
	Contains,
}

/// Which stock value a word fills in [`crate::StockArgs`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
	CacheFolder,
	NoSound,
	/// `-debug` and the words that also turn debug mode on.
	Debug,
	ServerName,
	BindAddress,
	Port,
	ConnectAddress,
	Password,
}

/// What our programs do with a recognised word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
	/// The word has its stock effect: it fills a setting.
	Applied(Setting),
	/// Recognised, not built yet: one `not implemented: <word>` notice (spec CL52).
	NotImplemented,
	/// Recognised and nothing to do (we have no Steam): no notice.
	Silent,
}

/// How a server checks the value of a next-word argument while it reads the line (spec CL5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueCheck {
	None,
	/// Not empty after trimming.
	Text,
	/// An integer; the port rules decide what range keeps it.
	Port,
	/// Four decimal numbers 0..255 separated by dots.
	Address,
	/// `true` or `false`, any case.
	Switch,
	/// The administrator account rule (spec CL21).
	AccountName,
}

/// Which programs read a spelling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Programs {
	Client,
	Server,
	Both,
}

impl Programs {
	pub fn includes(self, program: Program) -> bool {
		matches!(
			(self, program),
			(Programs::Both, _)
				| (Programs::Client, Program::Client)
				| (Programs::Server, Program::Server)
		)
	}
}

/// One spelling of the stock's command line.
#[derive(Debug, Clone, Copy)]
pub struct Word {
	pub spelling: &'static str,
	pub form: Form,
	pub programs: Programs,
	pub effect: Effect,
	pub check: ValueCheck,
	/// The value as `--help` writes it (`<path>`), empty for a word without one.
	pub value_hint: &'static str,
	/// One line for `--help`.
	pub summary: &'static str,
}

impl Word {
	/// Whether this row is the one for `word`.
	pub fn matches(&self, word: &str) -> bool {
		match self.form {
			Form::Exact | Form::NextWord => word == self.spelling,
			Form::Prefix => word.starts_with(self.spelling),
			Form::Contains => word.contains(self.spelling),
		}
	}
}
