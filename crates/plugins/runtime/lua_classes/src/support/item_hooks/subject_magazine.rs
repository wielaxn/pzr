//! `ItemCodeOnCreate.onCreateSubjectMagazine`: a magazine of the item's subjects with a date (spec: sim/item-oncreate.md OC8, OC4).
//! Also the date and the month name the other magazines share.

use pz_data_items::creation_tables::{Magazine, stock_tables};
use pz_items::inventory::ItemId;
use pz_lua::Exception;

use super::draw::{
	LITERATURE_TITLE, below, has_tag, hook_item, pick, quirks, set_mod_text, set_name, start_year,
	text_of, text_with,
};
use super::magazine_date::{DateRange, MagazineDate, draw_date};
use crate::support::builder::Ctx;

const NEW_TAG: &str = "base:new";
const TITLE_KEY_PREFIX: &str = "IGUI_MagazineTitle_";
const MONTH_TEXT_PREFIX: &str = "Sandbox_StartMonth_option";
const NAME_WITH_ISSUE: &str = "IGUI_MagazineName";
/// OC4: the earliest year of a subject magazine's date.
const SUBJECT_EARLIEST_YEAR: i32 = 1970;

/// Draws the date of the magazine `item`, from `earliest_year` or, with quirk Q337 off, from the magazine's own first year.
pub fn draw_magazine_date(
	c: &Ctx<'_, '_>,
	item: ItemId,
	earliest_year: i32,
	first_year: Option<i32>,
) -> Result<MagazineDate, Exception> {
	let faithful = quirks(c)?.magazine_date_ignores_first_year;
	let range = DateRange {
		start_year: start_year(c),
		earliest_year: earliest_year_of_date(faithful, earliest_year, first_year),
		is_new: has_tag(c, item, NEW_TAG)?,
		limit_months_of_1993: faithful,
	};
	Ok(draw_date(range, &mut |bound| below(c, bound.max(0) as usize) as i32))
}

/// The earliest year a magazine's date can have: the table's constant with quirk Q337, else the magazine's own first year when it has one.
fn earliest_year_of_date(
	date_ignores_first_year: bool,
	constant: i32,
	first_year: Option<i32>,
) -> i32 {
	// pzr:quirk Q337 faithful.items.magazine-date-range the date ignores the magazine's own first year and tests the year 1993 for the limited months; the clean profile honours both
	if date_ignores_first_year {
		constant
	} else {
		first_year.unwrap_or(constant)
	}
}

/// The name of a month in the language in force (`Sandbox_StartMonth_option<m>`).
pub fn month_name(
	c: &Ctx<'_, '_>,
	month: u32,
) -> String {
	text_of(c, &format!("{MONTH_TEXT_PREFIX}{month}"))
}

/// The name `Title: Month Year` of a dated magazine.
pub fn dated_name(
	c: &Ctx<'_, '_>,
	title: &str,
	date: MagazineDate,
) -> String {
	text_with(c, NAME_WITH_ISSUE, &[title, &month_name(c, date.month), &date.year.to_string()])
}

/// The magazines that carry any subject of the list in order, one entry for each subject that names them; with no subject, every magazine.
fn candidates<'a>(
	magazines: &'a [Magazine],
	subjects: &[String],
) -> Vec<&'a Magazine> {
	if subjects.is_empty() {
		return magazines.iter().collect();
	}
	subjects
		.iter()
		.flat_map(|subject| magazines.iter().filter(move |magazine| magazine.has_subject(subject)))
		.collect()
}

pub fn on_create_subject_magazine(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let subjects =
		c.host.world()?.items().item(item.id).facts().models().magazine_subjects().to_vec();
	let found = candidates(stock_tables().magazines(), &subjects);
	if found.is_empty() {
		return Err(crate::support::host::fail("no magazine has the item's subjects"));
	}
	let magazine = *pick(c, &found);
	let date = draw_magazine_date(c, item.id, SUBJECT_EARLIEST_YEAR, Some(magazine.first_year))?;
	let title_key = format!("{TITLE_KEY_PREFIX}{}", magazine.id);
	let name = dated_name(c, &text_of(c, &title_key), date);
	set_mod_text(
		c,
		item.id,
		LITERATURE_TITLE,
		&format!("{title_key}_{}_{}", date.month, date.year),
	)?;
	set_name(c, item.id, &name)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn magazine(
		id: &str,
		subjects: &[&str],
	) -> Magazine {
		Magazine {
			id: id.to_owned(),
			first_year: 1970,
			subjects: subjects.iter().map(|s| (*s).to_owned()).collect(),
		}
	}

	#[test]
	fn the_faithful_date_ignores_the_first_year_and_the_clean_one_honours_it() {
		assert_eq!(earliest_year_of_date(true, 1970, Some(1988)), 1970);
		assert_eq!(earliest_year_of_date(false, 1970, Some(1988)), 1988);
	}

	#[test]
	fn a_magazine_without_a_first_year_keeps_the_constant_in_every_profile() {
		assert_eq!(earliest_year_of_date(false, 1953, None), 1953);
	}

	#[test]
	fn an_item_without_subjects_draws_from_every_magazine() {
		let magazines = [magazine("A", &["tech"]), magazine("B", &["sports"])];
		assert_eq!(candidates(&magazines, &[]).len(), 2);
	}

	#[test]
	fn the_candidates_follow_the_subject_list_in_order() {
		let magazines =
			[magazine("A", &["tech"]), magazine("B", &["sports"]), magazine("C", &["tech"])];
		let subjects = ["tech".to_owned()];
		let found: Vec<&str> =
			candidates(&magazines, &subjects).iter().map(|m| m.id.as_str()).collect();
		assert_eq!(found, ["A", "C"]);
	}

	#[test]
	fn a_magazine_with_two_of_the_subjects_stands_twice() {
		let magazines = [magazine("A", &["tech", "sports"])];
		let subjects = ["tech".to_owned(), "sports".to_owned()];
		assert_eq!(candidates(&magazines, &subjects).len(), 2);
	}
}
