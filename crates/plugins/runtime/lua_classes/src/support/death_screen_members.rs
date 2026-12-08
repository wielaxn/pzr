//! The texts the death screen asks of the clock: how long the character survived, how many zombies it killed and the game mode (spec
//! player-death PE9).

use pz_actors::body_health::body_state::BodyHealth;
use pz_actors::death::survived_text::{Unit, UnitWords, time_survived_text, zombie_count_key};
use pz_data_text::translations::TextArg;
use pz_lua::{Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::fail;
use crate::support::params::class;
use crate::support::target::Target;

/// The key of the sentence around the survived time, the one of the game mode line and the prefix of a mode's own title.
const SURVIVED_FOR_KEY: &str = "IGUI_Gametime_SurvivedFor";
const GAME_MODE_KEY: &str = "IGUI_Gametime_GameMode";
const MODE_TITLE_PREFIX: &str = "IGUI_Gametime_";
/// The suffix a debug game adds to the mode line.
const DEBUG_SUFFIX: &str = " (DEBUG)";

/// The unit words of the translation (`IGUI_Gametime_year`, `..._years`; the plural of a second is spelt `secondes` in the key).
struct TranslatedWords<'a>(&'a Ctx<'a, 'a>);

impl TranslatedWords<'_> {
	fn text(&self, key: &str) -> String {
		self.0
			.host
			.client()
			.texts
			.borrow()
			.get_text_or_null(key, &[])
			.unwrap_or_else(|| key.to_owned())
	}
}

impl UnitWords for TranslatedWords<'_> {
	fn word(&self, unit: Unit, plural: bool) -> String {
		let key = match (unit, plural) {
			(Unit::Year, false) => "IGUI_Gametime_year",
			(Unit::Year, true) => "IGUI_Gametime_years",
			(Unit::Month, false) => "IGUI_Gametime_month",
			(Unit::Month, true) => "IGUI_Gametime_months",
			(Unit::Day, false) => "IGUI_Gametime_day",
			(Unit::Day, true) => "IGUI_Gametime_days",
			(Unit::Hour, false) => "IGUI_Gametime_hour",
			(Unit::Hour, true) => "IGUI_Gametime_hours",
			(Unit::Minute, false) => "IGUI_Gametime_minute",
			(Unit::Minute, true) => "IGUI_Gametime_minutes",
			(Unit::Second, false) => "IGUI_Gametime_second",
			(Unit::Second, true) => "IGUI_Gametime_secondes",
		};
		self.text(key)
	}
}

fn body_of_player(c: &Ctx<'_, '_>) -> Result<BodyHealth, Exception> {
	let Target::Player(player) = c.character_arg(0)? else {
		return Err(fail("the character has no body"));
	};
	c.host.world()?.part::<BodyHealth>(player).map_err(fail)
}

fn survived(c: &Ctx<'_, '_>) -> Result<String, Exception> {
	let body = body_of_player(c)?;
	Ok(time_survived_text(
		body.hours_survived as f32,
		&TranslatedWords(c),
	))
}

fn with_argument(key: &str, argument: &str, c: &Ctx<'_, '_>) -> String {
	c.host
		.client()
		.texts
		.borrow()
		.get_text_or_null(key, &[TextArg::Text(argument.to_owned())])
		.unwrap_or_else(|| key.to_owned())
}

/// `getTimeSurvived`, `getDeathString`, `getZombieKilledText` and `getGameModeText` of `GameTime`.
pub fn death_screen_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getTimeSurvived", &[class("IsoPlayer")], "String", |c| {
		Ok(Return::Text(survived(c)?))
	})
	.method("getDeathString", &[class("IsoPlayer")], "String", |c| {
		let time = survived(c)?;
		Ok(Return::Text(with_argument(SURVIVED_FOR_KEY, &time, c)))
	})
	.method(
		"getZombieKilledText",
		&[class("IsoPlayer")],
		"String",
		|c| {
			let kills = body_of_player(c)?.zombie_kills;
			Ok(Return::Text(with_argument(
				zombie_count_key(kills),
				&kills.to_string(),
				c,
			)))
		},
	)
	.method("getGameModeText", &[], "String", |c| {
		let client = c.host.client();
		let mode = client.setup.borrow().game_mode_text().to_owned();
		let title = client
			.texts
			.borrow()
			.get_text_or_null(&format!("{MODE_TITLE_PREFIX}{mode}"), &[])
			.unwrap_or(mode);
		let suffix = if client.debug.mode() {
			DEBUG_SUFFIX
		} else {
			""
		};
		Ok(Return::Text(with_argument(
			GAME_MODE_KEY,
			&format!("{title}{suffix}"),
			c,
		)))
	})
}
