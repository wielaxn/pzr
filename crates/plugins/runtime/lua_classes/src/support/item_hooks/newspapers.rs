//! The newspaper creation functions (spec: sim/item-oncreate.md OC9, OC5): the old newspaper of a weighted paper, the recent newspaper of one
//! of four papers and an issue, and the four items that fix the paper.

use pz_data_items::creation_tables::{Newspaper, stock_tables};
use pz_lua::{Exception, Value};

use super::draw::{
	COLLECTIBLE_KEY, LITERATURE_TITLE, below, has_tag, hook_item, pick, pick_weighted,
	set_mod_data, set_mod_text, set_name, text_of, text_with,
};
use super::print_media::write_print_media;
use crate::support::builder::Ctx;
use crate::support::host::fail;

const OLD_NEWSPAPER_TABLE: &str = "old_newspaper_list";
const OLD_TITLE_KEY_PREFIX: &str = "IGUI_NewspaperTitle_";
const NEWSPAPER_NAME: &str = "IGUI_Newspaper_Name";
const ISSUE_TITLE_PREFIX: &str = "Print_Media_";
const ISSUE_TITLE_SUFFIX: &str = "_title";
const LATEST_ISSUE_TAG: &str = "base:newspaper_new";

const KENTUCKY_HERALD: &str = "KentuckyHerald";
const KNOX_KNEWS: &str = "KnoxKnews";
const LOUISVILLE_SUN_TIMES: &str = "LouisvilleSunTimes";
const NATIONAL_DISPATCH: &str = "NationalDispatch";

/// The old newspaper: the paper from the weighted table, named `Display name: Paper`.
pub fn on_create_old_newspaper(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let paper = pick_weighted(c, stock_tables().rows(OLD_NEWSPAPER_TABLE));
	let title = text_of(c, &format!("{OLD_TITLE_KEY_PREFIX}{}", paper.id));
	let name = text_with(c, NEWSPAPER_NAME, &[&item.display_name, &title]);
	set_mod_text(c, item.id, COLLECTIBLE_KEY, &name)?;
	set_name(c, item.id, &name)
}

/// The recent newspaper: one of the four papers with equal chance, then an issue.
pub fn on_create_recent_newspaper(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let papers = stock_tables().newspapers();
	let paper = pick(c, papers);
	let latest = has_tag(c, item.id, LATEST_ISSUE_TAG)?;
	write_issue(c, item.id, paper, latest)
}

pub fn on_create_dispatch_newspaper(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	fixed_paper(c, NATIONAL_DISPATCH)
}

pub fn on_create_herald_newspaper(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	fixed_paper(c, KENTUCKY_HERALD)
}

pub fn on_create_knews_newspaper(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	fixed_paper(c, KNOX_KNEWS)
}

pub fn on_create_times_newspaper(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	fixed_paper(c, LOUISVILLE_SUN_TIMES)
}

/// A new newspaper of one paper: an issue uniform over its issues, or its last when the item has the latest-issue tag.
fn fixed_paper(
	c: &Ctx<'_, '_>,
	paper_id: &str,
) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let paper = stock_tables()
		.newspapers()
		.iter()
		.find(|paper| paper.id == paper_id)
		.ok_or_else(|| fail(format!("no newspaper {paper_id}")))?;
	let latest = has_tag(c, item.id, LATEST_ISSUE_TAG)?;
	write_issue(c, item.id, paper, latest)
}

fn write_issue(
	c: &Ctx<'_, '_>,
	item: pz_items::inventory::ItemId,
	paper: &Newspaper,
	latest: bool,
) -> Result<(), Exception> {
	let at = if latest {
		paper.issues.len().saturating_sub(1)
	} else {
		below(c, paper.issues.len())
	};
	let issue = paper.issues.get(at).ok_or_else(|| fail("a paper without issues"))?;
	let title_key = format!("{ISSUE_TITLE_PREFIX}{issue}{ISSUE_TITLE_SUFFIX}");
	write_print_media(c, item, issue, &paper.id.to_ascii_lowercase())?;
	set_name(c, item, &text_of(c, &title_key))?;
	set_mod_data(c, item, LITERATURE_TITLE, &Value::text(&title_key))
}
