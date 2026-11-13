//! `ItemCodeOnCreate.onCreateSubjectBook`: a book of the item's subjects and cover (spec: sim/item-oncreate.md OC7).

use pz_data_items::creation_tables::{Book, BookCover, stock_tables};
use pz_lua::Exception;

use super::draw::{LITERATURE_TITLE, hook_item, pick, set_mod_text, set_name, text_of, text_with};
use crate::support::builder::Ctx;

const HARD_TAGS: [&str; 3] = ["base:hardcover", "base:hollowbook", "base:fancybook"];
const SOFT_TAG: &str = "base:softcover";
const TITLE_KEY_PREFIX: &str = "IGUI_BookTitle_";
const NAME_WITHOUT_ISSUE: &str = "IGUI_MagazineNameNoIssue";

/// The cover the item has: hard with any hard tag, soft with the soft tag, otherwise either.
fn cover_of(
	c: &Ctx<'_, '_>,
	item: pz_items::inventory::ItemId,
) -> Result<BookCover, Exception> {
	let world = c.host.world()?;
	let items = world.items();
	let facts = items.item(item).facts();
	let hard = HARD_TAGS.iter().any(|tag| facts.has_tag(tag));
	let soft = facts.has_tag(SOFT_TAG);
	Ok(match (hard, soft) {
		(true, false) => BookCover::Hard,
		(false, true) => BookCover::Soft,
		_ => BookCover::Both,
	})
}

fn subjects_of(
	c: &Ctx<'_, '_>,
	item: pz_items::inventory::ItemId,
) -> Result<Vec<String>, Exception> {
	Ok(c.host.world()?.items().item(item).facts().models().book_subjects().to_vec())
}

/// The books whose cover matches and that have at least one of the subjects.
fn candidates<'a>(
	books: &'a [Book],
	cover: BookCover,
	subjects: &[String],
) -> Vec<&'a Book> {
	books
		.iter()
		.filter(|book| book.cover.matches(cover) && book.has_any_subject(subjects))
		.collect()
}

pub fn on_create_subject_book(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let cover = cover_of(c, item.id)?;
	let subjects = subjects_of(c, item.id)?;
	let found = candidates(stock_tables().books(), cover, &subjects);
	if found.is_empty() {
		return Err(crate::support::host::fail("no book has the item's subjects"));
	}
	let book = pick(c, &found);
	let title_key = format!("{TITLE_KEY_PREFIX}{}", book.id);
	let name = text_with(c, NAME_WITHOUT_ISSUE, &[&item.display_name, &text_of(c, &title_key)]);
	set_mod_text(c, item.id, LITERATURE_TITLE, &title_key)?;
	set_name(c, item.id, &name)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn book(
		id: &str,
		cover: BookCover,
		subjects: &[&str],
	) -> Book {
		Book {
			id: id.to_owned(),
			cover,
			subjects: subjects.iter().map(|s| (*s).to_owned()).collect(),
		}
	}

	#[test]
	fn a_hard_item_takes_hard_and_either_cover_books_with_one_of_its_subjects() {
		let books = [
			book("A", BookCover::Hard, &["history"]),
			book("B", BookCover::Soft, &["history"]),
			book("C", BookCover::Both, &["history", "art"]),
			book("D", BookCover::Hard, &["art"]),
		];
		let found = candidates(&books, BookCover::Hard, &["history".to_owned()]);
		assert_eq!(found.iter().map(|b| b.id.as_str()).collect::<Vec<_>>(), ["A", "C"]);
	}

	#[test]
	fn an_item_of_either_cover_takes_every_cover() {
		let books = [book("A", BookCover::Hard, &["x"]), book("B", BookCover::Soft, &["x"])];
		assert_eq!(candidates(&books, BookCover::Both, &["x".to_owned()]).len(), 2);
	}

	#[test]
	fn a_repeated_subject_does_not_change_the_candidates() {
		let books = [book("A", BookCover::Both, &["x"])];
		let subjects = ["x".to_owned(), "x".to_owned()];
		assert_eq!(candidates(&books, BookCover::Both, &subjects).len(), 1);
	}
}
