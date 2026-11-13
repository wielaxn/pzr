//! `ItemCodeOnCreate.onCreateComicBook` and `onCreateComicBookRetail` (spec: sim/item-oncreate.md OC11).

use pz_data_items::creation_tables::{ComicBook, stock_tables};
use pz_lua::Exception;

use super::draw::{
	LITERATURE_TITLE, below, hook_item, pick, set_mod_text, set_name, text_of, text_with,
};
use crate::support::builder::Ctx;

const TITLE_KEY_PREFIX: &str = "IGUI_ComicTitle_";
const NAME_WITHOUT_ISSUE: &str = "IGUI_MagazineNameNoIssue";
const NAME_WITH_ISSUE: &str = "IGUI_MagazineName";
const ISSUE_MARK: char = '#';

/// The issue number written with as many digits as the largest issue number has, zero padded.
fn padded_issue(
	issue: u32,
	issue_count: u32,
) -> String {
	let width = issue_count.to_string().len();
	format!("{issue:0width$}")
}

fn write_comic(
	c: &Ctx<'_, '_>,
	comic: &ComicBook,
) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let title_key = format!("{TITLE_KEY_PREFIX}{}", comic.id);
	let title = text_of(c, &title_key);
	if comic.issues == 0 {
		set_name(c, item.id, &text_with(c, NAME_WITHOUT_ISSUE, &[&item.display_name, &title]))?;
		return set_mod_text(c, item.id, LITERATURE_TITLE, &title_key);
	}
	let issue = below(c, comic.issues as usize) as u32;
	let issue_text = format!("{ISSUE_MARK}{}", padded_issue(issue, comic.issues));
	set_name(
		c,
		item.id,
		&text_with(c, NAME_WITH_ISSUE, &[&item.display_name, &title, &issue_text]),
	)?;
	set_mod_text(c, item.id, LITERATURE_TITLE, &format!("{title_key}{ISSUE_MARK}{issue}"))
}

pub fn on_create_comic_book(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_comic(c, pick(c, stock_tables().comics()))
}

/// The retail comic: uniform over the comics in print (the engine redraws until one is).
pub fn on_create_comic_book_retail(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let in_print: Vec<&ComicBook> =
		stock_tables().comics().iter().filter(|comic| comic.in_print).collect();
	let comic = pick(c, &in_print);
	write_comic(c, comic)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn an_issue_is_written_with_as_many_digits_as_the_issue_count_has() {
		assert_eq!(padded_issue(2, 201), "002");
		assert_eq!(padded_issue(10, 99), "10");
		assert_eq!(padded_issue(0, 3), "0");
		assert_eq!(padded_issue(7, 100), "007");
	}
}
