//! What a host keeps of the loot tables and options between fills: the tables are read from the Lua once and the options once, until the script asks
//! for them again (sandbox-effects.md SB-Q2: the values are copied when a world starts and when the distributions are read again).

use std::cell::RefCell;
use std::rc::Rc;

use pz_items::loot_fill::{LootOptions, LootTables};
use pz_lua::{Exception, Lua};

use super::settings::read_loot_options;
use super::tables_reader::read_tables;
use crate::support::host::Host;

/// The tables and options of one host.
#[derive(Default)]
pub struct LootCache {
	tables: RefCell<Option<Rc<LootTables>>>,
	options: RefCell<Option<Rc<LootOptions>>>,
}

impl LootCache {
	/// The tables, read from the VM's globals at the first ask.
	pub fn tables(
		&self,
		lua: &Lua,
	) -> Result<Rc<LootTables>, Exception> {
		if let Some(tables) = self.tables.borrow().as_ref() {
			return Ok(tables.clone());
		}
		let tables = Rc::new(read_tables(lua)?);
		self.tables.replace(Some(tables.clone()));
		Ok(tables)
	}

	/// The options, read from the sandbox options at the first ask.
	pub fn options(
		&self,
		host: &Host,
	) -> Rc<LootOptions> {
		if let Some(options) = self.options.borrow().as_ref() {
			return options.clone();
		}
		let options = Rc::new(read_loot_options(&host.options().sandbox));
		self.options.replace(Some(options.clone()));
		options
	}

	/// `ItemPicker.Parse`: the tables and the options are read again at the next fill.
	pub fn read_again(&self) {
		self.tables.replace(None);
		self.options.replace(None);
	}

	/// `ItemPicker.InitSandboxLootSettings`: the options are read again at the next fill.
	pub fn read_options_again(&self) {
		self.options.replace(None);
	}
}
