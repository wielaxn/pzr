//! The Lua surface of the danger chain on a headless player: every name the shipped Lua calls on a body part and on the body is answered with a
//! value of its type (the census of spec ui/body-and-moodles section 4), the wounds scripts make have the flags and times of the stock, and the
//! shipped treatment actions run on a wounded player (spec injury-medicine D4, D5, D7, F1 to F3). Needs the install named in `.local/config.toml`
//! and the API list (`.local/lua-api/surface.txt`); without them the tests say so and pass.

use pz_lua::Value;
use pz_lua_api::{ClientStart, DEFAULT_SURFACE_LIST, LuaHost};
use pz_probe_kit::config::{oracle_install, repo_root};

fn booted() -> Option<LuaHost> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	if !repo_root().join(DEFAULT_SURFACE_LIST).is_file() {
		eprintln!("skipped: no API list at {DEFAULT_SURFACE_LIST} (tools/gen_lua_api)");
		return None;
	}
	Some(LuaHost::boot_client(&install, None, &ClientStart::default()).expect("the client boots"))
}

fn run(host: &LuaHost, chunk: &str) -> Vec<Value> {
	host.lua()
		.eval(chunk, "=first_aid")
		.unwrap_or_else(|why| panic!("{chunk}: {why}"))
}

/// A player of a simulated world and its hand, as globals of the VM.
const PLAYER_AND_HAND: &str = "
	local desc = SurvivorFactory.CreateSurvivor()
	player = IsoPlayer.new(getCell(), desc, 10, 10, 0)
	body = player:getBodyDamage()
	hand = body:getBodyPart(BodyPartType.Hand_L)
	return true";

/// The number getters of a body part the shipped Lua calls (the lists of body-and-moodles section 4), and the boolean ones.
const NUMBER_GETTERS: &[&str] = &[
	"getAdditionalPain",
	"getAlcoholLevel",
	"getBandageNeededDamageLevel",
	"getBiteTime",
	"getBleedingTime",
	"getBurnTime",
	"getComfreyFactor",
	"getCutTime",
	"getDeepWoundTime",
	"getDistToCore",
	"getFractureTime",
	"getGarlicFactor",
	"getIndex",
	"getPlantainFactor",
	"getScratchTime",
	"getSkinSurface",
	"getSplintFactor",
	"getStitchTime",
	"getWetness",
	"getBandageLife",
	"getHealth",
	"getLastTimeBurnWash",
	"getPain",
	"getStiffness",
	"getWoundInfectionLevel",
];
const FLAG_GETTERS: &[&str] = &[
	"bitten",
	"bleeding",
	"deepWounded",
	"scratched",
	"isCut",
	"isGetBandageXp",
	"isGetSplintXp",
	"isGetStitchXp",
	"HasInjury",
	"bandaged",
	"haveBullet",
	"haveGlass",
	"isBurnt",
	"isDeepWounded",
	"isInfectedWound",
	"isNeedBurnWash",
	"stitched",
	"IsInfected",
	"IsFakeInfected",
	"isBandageDirty",
	"isSplint",
];
/// The text getters, each with a setter that gives it a text to answer.
const TEXT_GETTERS: &[(&str, &str)] = &[
	("getBandageType", "setBandageType"),
	("getSplintItem", "setSplintItem"),
	("manipulatingUsername", "setManipulatingUsername"),
];

/// Setters and makers with their arguments and the read that must show their effect.
const PART_EFFECTS: &[(&str, &str, &str)] = &[
	(
		"generateDeepWound",
		"",
		"hand:isDeepWounded() and hand:getDeepWoundTime() >= 15",
	),
	(
		"generateDeepShardWound",
		"",
		"hand:haveGlass() and hand:getPain() >= 10",
	),
	(
		"SetBitten",
		"true",
		"hand:bitten() and hand:getBiteTime() >= 50",
	),
	(
		"SetScratchedWeapon",
		"true",
		"hand:scratched() and hand:getBleedingTime() > 0",
	),
	(
		"setScratched",
		"true, false",
		"hand:scratched() and hand:getScratchTime() >= 7",
	),
	("setCut", "true", "hand:isCut() and hand:getCutTime() >= 10"),
	("setCut", "true, false", "hand:isCut()"),
	("setAdditionalPain", "3", "hand:getAdditionalPain() == 3"),
	("setAlcoholLevel", "2", "hand:getAlcoholLevel() == 2"),
	("setBleedingTime", "2", "hand:getBleedingTime() == 2"),
	(
		"setBurnTime",
		"5",
		"hand:isBurnt() and hand:getBurnTime() == 5",
	),
	("setComfreyFactor", "1", "hand:getComfreyFactor() == 1"),
	("setPlantainFactor", "1", "hand:getPlantainFactor() == 1"),
	("setGarlicFactor", "1", "hand:getGarlicFactor() == 1"),
	("setCutTime", "4", "hand:getCutTime() == 4"),
	("setDeepWoundTime", "6", "hand:getDeepWoundTime() == 6"),
	("setFractureTime", "7", "hand:getFractureTime() == 7"),
	("setHaveGlass", "true", "hand:haveGlass()"),
	("setInfectedWound", "true", "hand:isInfectedWound()"),
	("setNeedBurnWash", "true", "hand:isNeedBurnWash()"),
	("setScratchTime", "3", "hand:getScratchTime() == 3"),
	("setStiffness", "4", "hand:getStiffness() == 4"),
	("setStitched", "true", "hand:stitched()"),
	("setStitchTime", "2", "hand:getStitchTime() == 2"),
	("setWetness", "5", "hand:getWetness() == 5"),
	(
		"setWoundInfectionLevel",
		"1",
		"hand:getWoundInfectionLevel() == 1",
	),
	(
		"setBandaged",
		"true, 4, false, 'Bandage'",
		"hand:bandaged() and hand:getBandageLife() == 4",
	),
	(
		"setSplint",
		"true, 3",
		"hand:isSplint() and hand:getSplintFactor() == 3",
	),
	(
		"setHaveBullet",
		"true, 0",
		"hand:haveBullet() and hand:getPain() >= 50",
	),
	("setBleeding", "true", "hand:bleeding()"),
	(
		"setBurned",
		"",
		"hand:isBurnt() and hand:getBurnTime() >= 50",
	),
	("generateFracture", "30", "hand:getFractureTime() == 30"),
	("SetHealth", "80", "hand:getHealth() == 80"),
	("setGetBandageXp", "true", "hand:isGetBandageXp()"),
	("setGetStitchXp", "true", "hand:isGetStitchXp()"),
	("setGetSplintXp", "true", "hand:isGetSplintXp()"),
	("setBandageLife", "3", "hand:getBandageLife() == 3"),
	("setSplintFactor", "2", "hand:getSplintFactor() == 2"),
	("SetInfected", "true", "hand:IsInfected()"),
	("SetFakeInfected", "true", "hand:IsFakeInfected()"),
	(
		"RestoreToFullHealth",
		"",
		"hand:getHealth() == 100 and not hand:IsInfected() and not hand:bandaged()",
	),
];

/// The calls of the body on its parts, each with the read that must show its effect.
const BODY_EFFECTS: &[(&str, &str, &str)] = &[
	(
		"SetBandaged",
		"0, true, 4, false, 'Bandage'",
		"hand:bandaged()",
	),
	(
		"SetBitten",
		"1, true",
		"body:getBodyPart(BodyPartType.Hand_R):bitten()",
	),
	(
		"SetScratched",
		"2, true",
		"body:getBodyPart(BodyPartType.ForeArm_L):scratched()",
	),
	(
		"SetCut",
		"3, true",
		"body:getBodyPart(BodyPartType.ForeArm_R):isCut()",
	),
	(
		"SetBleeding",
		"4, true",
		"body:getBodyPart(BodyPartType.UpperArm_L):bleeding()",
	),
	(
		"HasInjury",
		"",
		"not body:HasInjury() and hand:setCut(true) == nil and body:HasInjury()",
	),
	("getRemotePainLevel", "", "body:getRemotePainLevel() == 0"),
	(
		"setInfected",
		"true",
		"body:isInfected() and body:getApparentInfectionLevel() >= 0",
	),
	(
		"setHealthFromFoodTimer",
		"5",
		"body:getHealthFromFoodTimer() == 5",
	),
	("setScratchedWindow", "true", "body:HasInjury()"),
];

// ledger: ui.body.lua.surface.001
// spec body-and-moodles section 4: every getter the shipped Lua calls on a body part answers with a value of its type (the unknown names of the
// API list answer nil, so a nil is a failure here), every setter and maker shows its effect through a getter, and every call of the body on its
// parts does.
#[test]
fn every_name_the_shipped_lua_calls_on_a_part_and_on_the_body_answers() {
	let Some(host) = booted() else {
		return;
	};
	run(&host, PLAYER_AND_HAND);
	let chunk = |names: &[&str], kind: &str| {
		let quoted: Vec<String> = names.iter().map(|name| format!("'{name}'")).collect();
		format!(
			"local bad = {{}}
			for _, name in ipairs({{{}}}) do
				local ok, value = pcall(function() return hand[name](hand) end)
				if not ok or type(value) ~= '{kind}' then bad[#bad + 1] = name .. '=' .. tostring(value) end
			end
			return table.concat(bad, ' ')",
			quoted.join(", ")
		)
	};
	assert_eq!(
		run(&host, &chunk(NUMBER_GETTERS, "number"))[0]
			.as_text()
			.as_deref(),
		Some(""),
		"number getters that failed"
	);
	assert_eq!(
		run(&host, &chunk(FLAG_GETTERS, "boolean"))[0]
			.as_text()
			.as_deref(),
		Some(""),
		"flag getters that failed"
	);
	for (getter, setter) in TEXT_GETTERS {
		let answer = run(
			&host,
			&format!("hand:{setter}('Base.Thing'); return hand:{getter}()"),
		);
		assert_eq!(
			answer[0].as_text().as_deref(),
			Some("Base.Thing"),
			"{getter}"
		);
	}
	let effect_chunk = |calls: &[(&str, &str, &str)], receiver: &str| {
		let entries: Vec<String> = calls
			.iter()
			.map(|(name, arguments, read)| {
				format!(
					"{{'{name}', function() {receiver}:{name}({arguments}) end, function() return {read} end}}"
				)
			})
			.collect();
		format!(
			"local bad = {{}}
			for _, entry in ipairs({{{}}}) do
				local desc = SurvivorFactory.CreateSurvivor()
				player = IsoPlayer.new(getCell(), desc, 10, 10, 0)
				body = player:getBodyDamage()
				hand = body:getBodyPart(BodyPartType.Hand_L)
				local ok, why = pcall(entry[2])
				local read_ok, shown = pcall(entry[3])
				if not ok or not read_ok or shown ~= true then bad[#bad + 1] = entry[1] .. ' -> ' .. tostring(why) .. ' / ' .. tostring(shown) end
			end
			return table.concat(bad, '; ')",
			entries.join(", ")
		)
	};
	assert_eq!(
		run(&host, &effect_chunk(PART_EFFECTS, "hand"))[0]
			.as_text()
			.as_deref(),
		Some(""),
		"part calls without their effect"
	);
	assert_eq!(
		run(&host, &effect_chunk(BODY_EFFECTS, "body"))[0]
			.as_text()
			.as_deref(),
		Some(""),
		"body calls without their effect"
	);
}

// ledger: ui.body.lua.surface.001
// spec injury-medicine W1, probes i2 and i5: a script's wounds set the flags and the times of the stock: a cut is a bleeding cut with a time of 10 to
// 20, a bite a bleeding bite with the infection, a deep wound a bleeding deep wound; a bandage clears the bleeding and cut flags and leaves the times.
#[test]
fn a_script_made_wound_has_the_flags_and_the_times_of_the_stock() {
	let Some(host) = booted() else {
		return;
	};
	run(&host, PLAYER_AND_HAND);
	let read = |chunk: &str| run(&host, chunk);
	let cut = read(
		"hand:setCut(true); return hand:isCut(), hand:bleeding(), hand:getCutTime(), hand:getPain()",
	);
	assert_eq!(
		(cut[0].as_bool(), cut[1].as_bool()),
		(Some(true), Some(true))
	);
	let time = cut[2].as_number().expect("a cut time");
	assert!((10.0..=20.0).contains(&time), "{time}");
	assert!((cut[3].as_number().unwrap() - 2.5 * time).abs() < 1e-3);
	let bandaged = read(
		"hand:setBandaged(true, 4, false, 'Bandage')
		 return hand:isCut(), hand:bleeding(), hand:getCutTime(), hand:bandaged(), hand:getBandageLife(), hand:getBandageType()",
	);
	assert_eq!(
		(
			bandaged[0].as_bool(),
			bandaged[1].as_bool(),
			bandaged[3].as_bool()
		),
		(Some(false), Some(false), Some(true))
	);
	assert_eq!(bandaged[2].as_number(), Some(time), "the time stays");
	assert_eq!(bandaged[4].as_number(), Some(4.0));
	assert_eq!(bandaged[5].as_text().as_deref(), Some("Bandage"));
	let bite = read(
		"local part = body:getBodyPart(BodyPartType.ForeArm_L); part:SetBitten(true); return part:bitten(), part:bleeding(), part:IsInfected(), part:getPain()",
	);
	assert_eq!(
		(bite[0].as_bool(), bite[1].as_bool(), bite[2].as_bool()),
		(Some(true), Some(true), Some(true))
	);
	assert_eq!(bite[3].as_number(), Some(50.0));
	let deep = read(
		"local part = body:getBodyPart(BodyPartType.Head); part:generateDeepWound(); return part:isDeepWounded(), part:bleeding(), part:getDeepWoundTime()",
	);
	assert_eq!(
		(deep[0].as_bool(), deep[1].as_bool()),
		(Some(true), Some(true))
	);
	assert!((15.0..=20.0).contains(&deep[2].as_number().unwrap()));
	let glass = read(
		"local part = body:getBodyPart(BodyPartType.Foot_L); part:setHaveGlass(true); return part:getPain()",
	);
	assert_eq!(glass[0].as_number(), Some(10.0));
}

// ledger: ui.body.lua.surface.001
// spec body-and-moodles section 4: a flag a script sets reads back (`isNeedBurnWash`), and a single-player body's remote pain level is 0.
#[test]
fn a_flag_set_by_a_script_is_read_back() {
	let Some(host) = booted() else {
		return;
	};
	run(&host, PLAYER_AND_HAND);
	let read = run(
		&host,
		"hand:setNeedBurnWash(true); hand:setStiffness(4); hand:setWetness(5); return hand:isNeedBurnWash(), hand:getStiffness(), hand:getWetness()",
	);
	assert_eq!(
		(read[0].as_bool(), read[1].as_number(), read[2].as_number()),
		(Some(true), Some(4.0), Some(5.0))
	);
}

#[test]
fn a_remote_pain_level_reads_zero_in_single_player() {
	let Some(host) = booted() else {
		return;
	};
	run(&host, PLAYER_AND_HAND);
	assert_eq!(
		run(&host, "return body:getRemotePainLevel()")[0].as_number(),
		Some(0.0)
	);
}

/// A fresh player with the items the first-aid actions use in the inventory, as globals of the VM.
const PLAYER_WITH_MEDICINE_BODY: &str = "
	local desc = SurvivorFactory.CreateSurvivor()
	player = IsoPlayer.new(getCell(), desc, 10, 10, 0)
	body = player:getBodyDamage()
	hand = body:getBodyPart(BodyPartType.Hand_L)
	local inventory = player:getInventory()
	bandage = inventory:AddItem('Base.Bandage')
	alcohol = inventory:AddItem('Base.AlcoholWipes')
	needle = inventory:AddItem('Base.SutureNeedle')
	inventory:AddItem('Base.Tweezers')
	plank = inventory:AddItem('Base.Plank')
	sheet = inventory:AddItem('Base.RippedSheets')";
const PLAYER_WITH_MEDICINE: &str = "
	local desc = SurvivorFactory.CreateSurvivor()
	player = IsoPlayer.new(getCell(), desc, 10, 10, 0)
	body = player:getBodyDamage()
	hand = body:getBodyPart(BodyPartType.Hand_L)
	local inventory = player:getInventory()
	bandage = inventory:AddItem('Base.Bandage')
	alcohol = inventory:AddItem('Base.AlcoholWipes')
	needle = inventory:AddItem('Base.SutureNeedle')
	inventory:AddItem('Base.Tweezers')
	plank = inventory:AddItem('Base.Plank')
	sheet = inventory:AddItem('Base.RippedSheets')
	return true";

/// The levels of the Doctor skill the durations were read at.
const DOCTOR_LEVELS: std::ops::RangeInclusive<u32> = 0..=10;
/// F2: the pain a treatment adds to a part at Doctor level 0, and how much a level takes off.
const STITCH_PAIN: f64 = 10.0;
const GLASS_REMOVAL_PAIN: f64 = 30.0;
const BULLET_REMOVAL_PAIN: f64 = 80.0;
const DISINFECT_PAIN: f64 = 52.0;
/// F3: stitches per level of Doctor, and the trials per level of the statistical gate.
const STITCH_TRIALS: u32 = 400;

/// Runs `body` at every Doctor level with a fresh wounded hand and the medicine in the inventory: the player is made once.
fn at_each_doctor_level(host: &LuaHost, body: &str) -> Vec<Value> {
	run(host, PLAYER_WITH_MEDICINE);
	run(
		host,
		&format!(
			"results = {{}}
			for level = {first}, {last} do
				player:setPerkLevelDebug(Perks.Doctor, level)
				{body}
			end
			return true",
			first = DOCTOR_LEVELS.start(),
			last = DOCTOR_LEVELS.end(),
		),
	);
	run(host, "return table.concat(results, ' ')")
}

fn numbers(values: &[Value]) -> Vec<f64> {
	values[0]
		.as_text()
		.expect("a text")
		.split_whitespace()
		.map(|word| word.parse().expect("a number"))
		.collect()
}

// ledger: sim.body.treatment.001
// spec injury-medicine F1 (66 readings): the shipped actions last 120 - 4 L (bandage and disinfectant), 150 - 4 L (stitches and glass), 250 - 6 L
// (bullet) and 140 - 4 L (splint) at Doctor level L from 0 to 10.
#[test]
fn the_shipped_actions_last_the_stock_durations_at_every_doctor_level() {
	let Some(host) = booted() else {
		return;
	};
	let readings = at_each_doctor_level(
		&host,
		"
		local actions = {
			ISApplyBandage:new(player, player, bandage, hand, true),
			ISDisinfect:new(player, player, alcohol, hand),
			ISStitch:new(player, player, needle, hand, true),
			ISRemoveGlass:new(player, player, hand),
			ISRemoveBullet:new(player, player, hand),
			ISSplint:new(player, player, plank, sheet, hand),
		}
		for _, action in ipairs(actions) do results[#results + 1] = tostring(action:getDuration()) end",
	);
	let durations = numbers(&readings);
	assert_eq!(durations.len(), 6 * DOCTOR_LEVELS.count());
	for (level, row) in durations.chunks(6).enumerate() {
		let l = level as f64;
		let expected = [
			120.0 - 4.0 * l,
			120.0 - 4.0 * l,
			150.0 - 4.0 * l,
			150.0 - 4.0 * l,
			250.0 - 6.0 * l,
			140.0 - 4.0 * l,
		];
		assert_eq!(row, expected, "Doctor level {level}");
	}
}

// ledger: sim.body.treatment.001
// spec injury-medicine D4, F2: the shipped bandage action on a bleeding cut leaves the part bandaged with a clean bandage, the bleeding and cut
// flags cleared and the wound's times as they were; the disinfectant leaves alcohol 4 and 52 pain, glass removal takes the glass out and leaves 30 - L
// pain, bullet removal takes the bullet out and leaves 80 - L pain and a bleeding deep wound, stitches stop the bleeding and leave 10 - L pain, and
// the splint's completion step answers true and changes nothing, as the stock's.
#[test]
fn the_shipped_actions_do_to_a_wounded_part_what_the_stock_measured() {
	let Some(host) = booted() else {
		return;
	};
	let read = |chunk: &str| run(&host, &format!("{PLAYER_WITH_MEDICINE_BODY} {chunk}"));
	let bandaged = read(
		"hand:setCut(true)
		 local time, bleeding_time = hand:getCutTime(), hand:getBleedingTime()
		 local done = ISApplyBandage:new(player, player, bandage, hand, true):complete()
		 return done, hand:bandaged(), hand:bleeding(), hand:isCut(), hand:isBandageDirty(), hand:getCutTime() - time, hand:getBleedingTime() - bleeding_time",
	);
	assert_eq!(bandaged[0].as_bool(), Some(true));
	assert_eq!(
		(
			bandaged[1].as_bool(),
			bandaged[2].as_bool(),
			bandaged[3].as_bool(),
			bandaged[4].as_bool()
		),
		(Some(true), Some(false), Some(false), Some(false))
	);
	assert_eq!(
		(bandaged[5].as_number(), bandaged[6].as_number()),
		(Some(0.0), Some(0.0))
	);
	let disinfected = read(
		"hand:setCut(true)
		 local done = ISDisinfect:new(player, player, alcohol, hand):complete()
		 return done, hand:getAlcoholLevel(), hand:getAdditionalPain()",
	);
	assert_eq!(disinfected[0].as_bool(), Some(true));
	assert_eq!(disinfected[1].as_number(), Some(4.0));
	assert_eq!(disinfected[2].as_number(), Some(DISINFECT_PAIN));
	let glass = read(
		"hand:setHaveGlass(true)
		 local done = ISRemoveGlass:new(player, player, hand):complete()
		 return done, hand:haveGlass(), hand:getAdditionalPain()",
	);
	assert_eq!(
		(glass[0].as_bool(), glass[1].as_bool(), glass[2].as_number()),
		(Some(true), Some(false), Some(GLASS_REMOVAL_PAIN))
	);
	let bullet = read(
		"hand:damageFromFirearm(10)
		 local done = ISRemoveBullet:new(player, player, hand):complete()
		 return done, hand:haveBullet(), hand:getAdditionalPain(), hand:isDeepWounded(), hand:bleeding(), hand:getDeepWoundTime()",
	);
	assert_eq!(
		(
			bullet[0].as_bool(),
			bullet[1].as_bool(),
			bullet[2].as_number()
		),
		(Some(true), Some(false), Some(BULLET_REMOVAL_PAIN))
	);
	assert_eq!(
		(bullet[3].as_bool(), bullet[4].as_bool()),
		(Some(true), Some(true))
	);
	assert!(
		(15.0..=25.0).contains(&bullet[5].as_number().unwrap()),
		"{}",
		bullet[5].as_number().unwrap()
	);
	let splinted = read(
		"hand:generateFracture(30)
		 local done = ISSplint:new(player, player, plank, sheet, hand):complete()
		 return done, hand:isSplint(), hand:getSplintFactor() > 0, hand:getFractureTime(), hand:getAdditionalPain()",
	);
	// the stock's completion step of the splint answers true and leaves the part as it was (probe i6, five items); the splint itself is put on by
	// the action's perform step, which needs the animation of the played character
	assert_eq!(
		(
			splinted[0].as_bool(),
			splinted[1].as_bool(),
			splinted[2].as_bool()
		),
		(Some(true), Some(false), Some(false))
	);
	assert_eq!(
		(splinted[3].as_number(), splinted[4].as_number()),
		(Some(30.0), Some(0.0))
	);
	let stitched = read(
		"hand:setCut(true)
		 local done = ISStitch:new(player, player, needle, hand, true):complete()
		 return done, hand:stitched(), hand:bleeding(), hand:getBleedingTime(), hand:isCut(), hand:getAdditionalPain(), hand:getStitchTime()",
	);
	assert_eq!(
		(
			stitched[0].as_bool(),
			stitched[1].as_bool(),
			stitched[2].as_bool()
		),
		(Some(true), Some(true), Some(false))
	);
	assert_eq!(
		(
			stitched[3].as_number(),
			stitched[4].as_bool(),
			stitched[5].as_number()
		),
		(Some(0.0), Some(true), Some(STITCH_PAIN))
	);
	assert!(stitched[6].as_number().unwrap() >= 1.0);
}

// ledger: sim.body.treatment.001
// spec injury-medicine F3: the stitch time starts at U(1 + L, 2.5 (1 + L)), 400 stitches per level of Doctor, the mean within 5 standard errors (the
// level is set again before each stitch: the action's own experience raises it).
#[test]
fn the_stitch_time_follows_the_doctor_level() {
	let Some(host) = booted() else {
		return;
	};
	let readings = at_each_doctor_level(
		&host,
		&format!(
			"for trial = 1, {STITCH_TRIALS} do
				player:setPerkLevelDebug(Perks.Doctor, level)
				hand:RestoreToFullHealth()
				hand:setCut(true)
				ISStitch:new(player, player, needle, hand, true):complete()
				results[#results + 1] = tostring(hand:getStitchTime())
			end"
		),
	);
	let times = numbers(&readings);
	assert_eq!(times.len(), STITCH_TRIALS as usize * DOCTOR_LEVELS.count());
	for (level, trials) in times.chunks(STITCH_TRIALS as usize).enumerate() {
		let (low, high) = (1.0 + level as f64, 2.5 * (1.0 + level as f64));
		assert!(
			trials.iter().all(|time| (low..=high).contains(time)),
			"level {level}: from {:?} to {:?}",
			trials.iter().cloned().fold(f64::MAX, f64::min),
			trials.iter().cloned().fold(f64::MIN, f64::max)
		);
		let mean = trials.iter().sum::<f64>() / trials.len() as f64;
		let standard_error = (high - low) / 12.0_f64.sqrt() / (trials.len() as f64).sqrt();
		assert!(
			(mean - (low + high) / 2.0).abs() < 5.0 * standard_error,
			"level {level}: mean {mean}"
		);
	}
}
