//! The climate classes through Lua (spec/sim/live-start.md LS18, LS34; spec/sim/calendar-climate.md "Control and reading"): every channel reads
//! 0 before the manager's first update and is live after it, the admin and override controls take effect, the season object answers, and the
//! scripts' colours are kept. Needs no game files.

mod sim_lua;

use pz_lua::Value;
use sim_lua::{Inputs, engine};

fn eval(source: &str) -> Vec<Value> {
	let engine = engine(&Inputs::without_items()).expect("the engine starts");
	engine.lua.eval(source, "=climate").unwrap_or_else(|e| panic!("{e}"))
}

const START_THE_CLOCK: &str = "
	local gt = getGameTime()
	gt:setYear(1993) gt:setMonth(6) gt:setDay(8) gt:setTimeOfDay(9.0) gt:setNightsSurvived(0)
";

#[test]
fn every_channel_reads_zero_before_the_first_update_and_is_live_after_it() {
	let results = eval(&format!(
		"{START_THE_CLOCK}
		 local c = getClimateManager()
		 local before = c:getTemperature() + c:getDayLightStrength() + c:getHumidity() + c:getWindIntensity() + c:getCloudIntensity()
		 c:update()
		 return before, c:getTemperature(), c:getDayLightStrength(), c:getNightStrength(), c:isRaining(), c:isUpdated()"
	));
	assert_eq!(results[0].as_number(), Some(0.0));
	let temperature = results[1].as_number().unwrap();
	assert!((5.0..30.0).contains(&temperature), "{temperature}");
	assert!(results[2].as_number().unwrap() > 0.7);
	assert_eq!(results[3].as_number(), Some(0.0));
	assert_eq!(results[4].as_bool(), Some(false));
	assert_eq!(results[5].as_bool(), Some(true));
}

#[test]
fn an_admin_temperature_reads_at_once_and_an_override_replaces_it_after() {
	let results = eval(&format!(
		"{START_THE_CLOCK}
		 local c = getClimateManager()
		 c:update()
		 local t = c:getClimateFloat(ClimateManager.FLOAT_TEMPERATURE)
		 t:setEnableAdmin(true) t:setAdminValue(33)
		 local admin = c:getTemperature()
		 t:setEnableAdmin(false) t:setEnableOverride(true) t:setOverride(-5, 1)
		 local override = c:getTemperature()
		 c:resetOverrides()
		 return admin, override, t:getName(), t:getMin(), t:getMax(), t:getFinalValue() == t:getInternalValue()"
	));
	assert_eq!(results[0].as_number(), Some(33.0));
	assert_eq!(results[1].as_number(), Some(-5.0));
	assert_eq!(results[2].as_text().as_deref(), Some("Temperature"));
	assert_eq!(results[3].as_number(), Some(-80.0));
	assert_eq!(results[4].as_number(), Some(80.0));
	assert_eq!(results[5].as_bool(), Some(true));
}

#[test]
fn the_season_object_answers_dawn_dusk_and_the_season_of_the_start_date() {
	let results = eval(&format!(
		"{START_THE_CLOCK}
		 local s = getClimateManager():getSeason()
		 local next = getClimateManager():getNextDay():getSeason()
		 return s:getDawn(), s:getDusk(), s:getSeason(), s:getSeasonDay(), s:getSeasonDays(), s:getDayMeanTemperature(),
		        next:getDawn(), ErosionMain.getInstance():getSeasons():getSeason()"
	));
	assert!((results[0].as_number().unwrap() - 7.05).abs() < 0.05);
	assert!((results[1].as_number().unwrap() - 21.58).abs() < 0.05);
	assert_eq!(results[2].as_number(), Some(2.0));
	assert_eq!(results[3].as_number(), Some(86.0));
	assert_eq!(results[4].as_number(), Some(142.0));
	assert!((results[5].as_number().unwrap() - 24.96).abs() < 0.05);
	assert!(results[6].as_number().unwrap() > results[0].as_number().unwrap() - 0.01);
	assert_eq!(results[7].as_number(), Some(2.0));
}

#[test]
fn the_scripts_colours_are_kept_by_the_manager_and_the_weather_period() {
	let results = eval(
		"local c = getClimateManager()
		 c:getColNightNoMoon():setExterior(0.25, 0.25, 0.25, 0.8)
		 c:getColNightNoMoon():setInterior(0.06, 0.06, 0.35, 0.4)
		 c:getFogTintStorm():setExterior(0.5, 0.45, 0.4, 1.0)
		 c:setSeasonColorDawn(0, 0, 0.57, 0.69, 0.75, 0.75, true)
		 local w = c:getWeatherPeriod()
		 w:getCloudColorReddish():setExterior(0.4, 0.05, 0.05, 0.6)
		 return w:isRunning(), w:hasStorm(), w:getTotalStrength()",
	);
	assert_eq!(results[0].as_bool(), Some(false));
	assert_eq!(results[1].as_bool(), Some(false));
	assert_eq!(results[2].as_number(), Some(0.0));
}

#[test]
fn the_moon_of_the_start_date_is_a_waning_gibbous_three_quarters() {
	let results = eval(&format!(
		"{START_THE_CLOCK}
		 return getClimateMoon():getMoonFloat(), getClimateMoon():getCurrentMoonPhase()"
	));
	assert_eq!(results[0].as_number(), Some(0.75));
	assert_eq!(results[1].as_number(), Some(5.0));
}

#[test]
fn the_class_table_has_the_channel_numbers() {
	let results = eval(
		"return ClimateManager.FLOAT_TEMPERATURE, ClimateManager.FLOAT_MAX, ClimateManager.BOOL_IS_SNOW, ClimateManager.COLOR_MAX",
	);
	assert_eq!(results[0].as_number(), Some(4.0));
	assert_eq!(results[1].as_number(), Some(13.0));
	assert_eq!(results[2].as_number(), Some(0.0));
	assert_eq!(results[3].as_number(), Some(2.0));
}
