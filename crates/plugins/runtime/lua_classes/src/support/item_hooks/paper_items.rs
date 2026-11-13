//! The mail, paperwork, stock certificate and scratch ticket creation functions (spec: sim/item-oncreate.md OC14): a name or a ground model from
//! a small table.

use pz_data_items::creation_tables::stock_tables;
use pz_lua::{Exception, Value};

use super::draw::{
	COLLECTIBLE_KEY, hook_item, in_range, one_in, pick, pick_weighted, set_mod_data, set_name,
	text_of, text_with,
};
use crate::support::builder::Ctx;

const MAIL_KEY_PREFIX: &str = "IGUI_";
const GENERIC_MAIL_TABLE: &str = "generic_mail_list";
const HANDWRITTEN_LETTER_TABLE: &str = "letter_handwritten_list";
const WORLD_STATIC_MODEL_KEY: &str = "worldStaticModel";
const CUSTOM_NAME_KEY: &str = "customName";
const PAPERWORK_MODEL_PREFIX: &str = "Paperwork";
const PAPERWORK_FIRST_MODEL: i32 = 1;
const PAPERWORK_LAST_MODEL: i32 = 6;
const STOCK_CERTIFICATE_FIRST_TABLE: &str = "stock_certificate_1_list";
const STOCK_CERTIFICATE_SECOND_TABLE: &str = "stock_certificate_2_list";
const SECOND_CERTIFICATE_ONE_IN: u32 = 2;
const SECOND_CERTIFICATE_MODEL: &str = "StockCertificate2";
const COMPANY_KEY_PREFIX: &str = "IGUI_";
const NAME_WITH_DISPLAY_NAME_NO_QUOTE: &str = "IGUI_ItemWithDisplayNameNoQuote";
const SCRATCH_TICKET_TABLE: &str = "scratch_ticket_prize";
const SCRATCH_TICKET_WINNER_NAME: &str = "IGUI_ScratchingTicketNameWinner";
const SCRATCH_TICKET_MODEL: &str = "ScratchTicket_Winner";

/// A letter named after a row of a weighted table: the text of the key `IGUI_<id>`.
fn write_letter(
	c: &Ctx<'_, '_>,
	table: &str,
) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let row = pick_weighted(c, stock_tables().rows(table));
	set_name(c, item.id, &text_of(c, &format!("{MAIL_KEY_PREFIX}{}", row.id)))
}

pub fn on_create_generic_mail(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_letter(c, GENERIC_MAIL_TABLE)
}

pub fn on_create_letter_handwritten(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	write_letter(c, HANDWRITTEN_LETTER_TABLE)
}

/// Paperwork: one of six ground models.
// pzr:dev D290 the item's texture is not set (the original names one: paperwork, second stock certificate, winning ticket, HunkZ); only the models are
pub fn on_create_paperwork(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let number = in_range(c, PAPERWORK_FIRST_MODEL, PAPERWORK_LAST_MODEL);
	set_mod_data(
		c,
		item.id,
		WORLD_STATIC_MODEL_KEY,
		&Value::text(&format!("{PAPERWORK_MODEL_PREFIX}{number}")),
	)
}

/// A stock certificate: a company of the first list, or with one chance in two of the second list and its own ground model. The name is
/// set by hand.
pub fn on_create_stock_certificate(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let second = one_in(c, SECOND_CERTIFICATE_ONE_IN);
	let table = if second {
		STOCK_CERTIFICATE_SECOND_TABLE
	} else {
		STOCK_CERTIFICATE_FIRST_TABLE
	};
	let company = pick(c, stock_tables().rows(table));
	if second {
		set_mod_data(c, item.id, WORLD_STATIC_MODEL_KEY, &Value::text(SECOND_CERTIFICATE_MODEL))?;
	}
	let company_text = text_of(c, &format!("{COMPANY_KEY_PREFIX}{}", company.id));
	let name = text_with(c, NAME_WITH_DISPLAY_NAME_NO_QUOTE, &[&item.display_name, &company_text]);
	set_mod_data(c, item.id, COLLECTIBLE_KEY, &Value::text(&item.display_name))?;
	set_mod_data(c, item.id, CUSTOM_NAME_KEY, &Value::text(&name))?;
	set_name(c, item.id, &name)?;
	c.host.world_mut()?.items_mut().item_mut(item.id).creation_mut().set_custom_name(true);
	Ok(())
}

/// A winning scratch ticket: a prize drawn by its weight.
pub fn on_create_scratch_ticket_winner(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	let item = hook_item(c)?;
	let prize = pick_weighted(c, stock_tables().rows(SCRATCH_TICKET_TABLE));
	set_mod_data(c, item.id, WORLD_STATIC_MODEL_KEY, &Value::text(SCRATCH_TICKET_MODEL))?;
	let name = text_with(c, SCRATCH_TICKET_WINNER_NAME, &[&item.display_name, &prize.id]);
	set_name(c, item.id, &name)
}
