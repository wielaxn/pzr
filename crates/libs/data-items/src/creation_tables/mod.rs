//! The tables the engine's item creation functions draw from: books, magazines, comic books, newspapers, the named colours and the
//! lists of ids (photos, jobs, letters, schematic recipes and the rest). The rows are the file `spec/data/item-oncreate-tables.tsv`,
//! compiled in; [`stock_tables`] reads them once. spec: sim/item-oncreate.md OC6.
//!
//! A table is a list of rows in the engine's registration order. A draw over a registry table is uniform over its rows; a list
//! table gives a row as many chances as its weight says. The drawing itself is the caller's: this module only knows what the rows are.

mod books;
mod colours;
mod comics;
mod magazines;
mod newspapers;
mod rows;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::sync::OnceLock;

pub use books::{Book, BookCover};
pub use colours::{NamedColour, parse_channels};
pub use comics::ComicBook;
pub use magazines::Magazine;
pub use newspapers::Newspaper;
pub use rows::TableRow;

const TABLE_FILE: &str = include_str!("../../../../../spec/data/item-oncreate-tables.tsv");

const BOOK_TABLE: &str = "book";
const MAGAZINE_TABLE: &str = "magazine";
const COMIC_TABLE: &str = "comic_book";
const NEWSPAPER_TABLE: &str = "newspaper";
const COLOUR_TABLE: &str = "colour";

/// Every creation table, by name, and the typed views of the five tables whose rows carry more than an id and a weight.
#[derive(Debug)]
pub struct CreationTables {
	lists: HashMap<String, Vec<TableRow>>,
	books: Vec<Book>,
	magazines: Vec<Magazine>,
	comics: Vec<ComicBook>,
	newspapers: Vec<Newspaper>,
	colours: Vec<NamedColour>,
}

impl CreationTables {
	/// Reads the tables from the text of a table file.
	pub fn parse(text: &str) -> CreationTables {
		let mut lists: HashMap<String, Vec<TableRow>> = HashMap::new();
		for row in rows::read_rows(text) {
			lists.entry(row.table.clone()).or_default().push(row);
		}
		let typed = |name: &str| lists.get(name).map(Vec::as_slice).unwrap_or_default();
		CreationTables {
			books: typed(BOOK_TABLE).iter().map(Book::from_row).collect(),
			magazines: typed(MAGAZINE_TABLE).iter().map(Magazine::from_row).collect(),
			comics: typed(COMIC_TABLE).iter().map(ComicBook::from_row).collect(),
			newspapers: typed(NEWSPAPER_TABLE).iter().map(Newspaper::from_row).collect(),
			colours: typed(COLOUR_TABLE).iter().map(NamedColour::from_row).collect(),
			lists,
		}
	}

	/// The rows of a table in file order; none for a name the file does not have.
	pub fn rows(
		&self,
		table: &str,
	) -> &[TableRow] {
		self.lists.get(table).map(Vec::as_slice).unwrap_or_default()
	}

	/// The books in the order of the engine's registry.
	pub fn books(&self) -> &[Book] {
		&self.books
	}

	/// The magazines in the order of the engine's registry.
	pub fn magazines(&self) -> &[Magazine] {
		&self.magazines
	}

	/// The comic books in the order of the engine's registry.
	pub fn comics(&self) -> &[ComicBook] {
		&self.comics
	}

	/// The newspapers (four papers with their issues).
	pub fn newspapers(&self) -> &[Newspaper] {
		&self.newspapers
	}

	/// The 142 named colours in the order of the random pick.
	pub fn colours(&self) -> &[NamedColour] {
		&self.colours
	}
}

/// The tables of the stock build, read once.
pub fn stock_tables() -> &'static CreationTables {
	static TABLES: OnceLock<CreationTables> = OnceLock::new();
	TABLES.get_or_init(|| CreationTables::parse(TABLE_FILE))
}
