//! The creation functions that give an item a person's name (spec: sim/item-oncreate.md OC15): ID cards and dog tags, the signet rings and the
//! business cards. A forename is drawn from the female list, the male list or either, a surname from the surname list; the text comes after.

use pz_data_items::creation_tables::stock_tables;
use pz_items::inventory::ItemId;
use pz_lua::Exception;

use super::draw::{below, hook_item, one_in, pick, set_name, text_with};
use super::print_media::nolans_title;
use crate::support::builder::Ctx;

const NAME_WITH_DISPLAY_NAME: &str = "IGUI_ItemWithDisplayName";
const NAME_WITH_JOB: &str = "IGUI_ItemWithDisplayNameAndJob";
const JOB_TABLE: &str = "job";
const JOB_KEY_PREFIX: &str = "IGUI_";
/// The locked-by number lies from 0 up to this, exclusive.
const LOCKED_BY_BOUND: usize = 1_000_000;
/// The chance of a female forename when the function does not say: one in this many.
const EITHER_SEX_ONE_IN: u32 = 2;
/// The items whose script makes them readable literature get the locked-by text (spec OC15).
const LOCKED_BY_TYPES: [&str; 7] = [
	"Base.BusinessCard_Personal",
	"Base.IDcard",
	"Base.IDcard_Female",
	"Base.IDcard_Male",
	"Base.IDcard_Stolen",
	"Base.Passport",
	"Base.PressID",
];

/// Which forename list a function draws from.
#[derive(Clone, Copy)]
enum Forenames {
	Female,
	Male,
	Either,
}

/// A forename and a surname, drawn over the registered lists; empty texts when no list is registered.
fn person_name(
	c: &Ctx<'_, '_>,
	forenames: Forenames,
) -> String {
	let names = c.host.survivor_names();
	let female = match forenames {
		Forenames::Female => true,
		Forenames::Male => false,
		Forenames::Either => one_in(c, EITHER_SEX_ONE_IN),
	};
	let forename = if female {
		names.female_at(below(c, names.female_count()))
	} else {
		names.male_at(below(c, names.male_count()))
	};
	let surname = names.surname_at(below(c, names.surname_count()));
	format!("{} {}", forename.unwrap_or_default(), surname.unwrap_or_default())
}

/// Locks the item to a number from 0 to 999,999 when it is one of the readable cards.
fn lock_if_readable(
	c: &Ctx<'_, '_>,
	item: ItemId,
	full_type: &str,
) -> Result<(), Exception> {
	if !LOCKED_BY_TYPES.contains(&full_type) {
		return Ok(());
	}
	let number = below(c, LOCKED_BY_BOUND);
	c.host.world_mut()?.items_mut().item_mut(item).creation_mut().set_locked_by(number.to_string());
	Ok(())
}

fn write_person_item(
	c: &Ctx<'_, '_>,
	forenames: Forenames,
) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let person = person_name(c, forenames);
	set_name(c, item.id, &text_with(c, NAME_WITH_DISPLAY_NAME, &[&item.display_name, &person]))?;
	let full_type = super::draw::full_type(c, item.id)?;
	lock_if_readable(c, item.id, &full_type)
}

pub fn on_create_id_card(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_person_item(c, Forenames::Either)
}

pub fn on_create_id_card_male(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_person_item(c, Forenames::Male)
}

pub fn on_create_id_card_female(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_person_item(c, Forenames::Female)
}

pub fn on_create_monogram(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_person_item(c, Forenames::Either)
}

/// A business card: the person and a job drawn from the job table.
pub fn on_create_business_card(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let job = pick(c, stock_tables().rows(JOB_TABLE));
	let job_text = super::draw::text_of(c, &format!("{JOB_KEY_PREFIX}{}", job.id));
	write_business_card(c, &job_text)
}

/// Nolan's business card: the job is the name of the used car lot.
pub fn on_create_business_card_nolan(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_business_card(c, &nolans_title(c))
}

fn write_business_card(
	c: &Ctx<'_, '_>,
	job: &str,
) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let person = person_name(c, Forenames::Either);
	set_name(c, item.id, &text_with(c, NAME_WITH_JOB, &[&item.display_name, &person, job]))?;
	let full_type = super::draw::full_type(c, item.id)?;
	lock_if_readable(c, item.id, &full_type)
}
