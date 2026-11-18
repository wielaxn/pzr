//! What a hand weapon answers about its script and its state (task WPN-1; spec: sim/weapon-items.md WI3 to WI6, WI9 and WI11, sim/weapon-firearms.md
//! WF4 to WF6 and "Lua-visible API", sim/weapon-wear.md WW1). The expected rows are the install's scripts as `tests/oracle/weapons/weapon_table.py` prints
//! them: the 22 guns, five melee weapons and three thrown items, one answer per getter. Skipped without the install.

mod sim_lua;

use pz_items::inventory::ItemId;
use pz_lua::Value;
use pz_lua_classes::support::target::Target;
use sim_lua::{Engine, Inputs, engine};

/// The getters of every weapon kind; the expected rows list their answers in this order.
const SHARED_GETTERS: &str = "getMinDamage,getMaxDamage,getMinRange,getMaxRange,getMinAngle,getMaxAngle,getMaxHitCount,getPushBackMod,getCriticalChance,getCriticalDamageMultiplier,getDoorDamage,getTreeDamage,getConditionLowerChance,getConditionMax,getEnduranceMod,getKnockdownMod,getSplatNumber,getSwingTime,getMinimumSwingTime,getBaseSpeed,isTwoHandWeapon,isRanged,isUseEndurance,getSwingSound";
/// The getters of a gun, after the shared ones.
const GUN_GETTERS: &str = "getSoundRadius,getSoundVolume,getAimingTime,getRecoilDelay,getReloadTime,getHitChance,getJamGunChance,getMinSightRange,getMaxSightRange,getProjectileCount,getProjectileSpread,getStopPower,getAimingPerkHitChanceModifier,getAimingPerkCritModifier,getAmmoPerShoot,getMaxAmmo,getClipSize,getWeaponReloadType,getFireMode,getAmmoType,getMagazineType,isAimedFirearm,isRackAfterShoot,haveChamber,isInsertAllBulletsReload,isManuallyRemoveSpentRounds,isPiercingBullets,isRangeFalloff";

/// The 22 firearms (`tests/oracle/weapons/weapon_table.py guns`, weapon-items WI11).
const GUNS: [(&str, &str); 22] = [
	(
		"AssaultRifle",
		"1,1.6,0.61,30,0.965,1,2,0.3,20,4,5,0,200,10,1,4,3,0.5,0.5,1,true,true,false,M16Shoot,150,35,40,15,25,50,1,2,10,1,0,2,4,6,1,30,0,boltaction,Auto,base:bullets_556,Base.556Clip,true,false,true,false,false,true,false",
	),
	(
		"AssaultRifle2",
		"1.2,2,0.61,40,0.95,1,1,0.3,30,4,5,0,200,10,1,2,3,0.5,0.5,1,true,true,false,M14Shoot,170,30,50,20,25,50,1,2,10,1,0,2,4,6,1,20,20,boltaction,Single,base:bullets_308,Base.M14Clip,true,false,true,false,false,true,false",
	),
	(
		"DoubleBarrelShotgun",
		"1.5,2.2,0.67,15,0.9,1,9,0.8,70,12,30,0,200,10,1,8,5,2,0,1,true,true,false,DoubleBarrelShotgunShoot,200,200,40,30,25,65,0,3,9,9,0.6,40,4,6,1,2,0,doublebarrelshotgun,Single,base:shotgun_shells,nil,true,false,false,true,false,false,true",
	),
	(
		"DoubleBarrelShotgunSawnoff",
		"1.2,1.8,0.67,8,0.9,1,9,0.8,50,8,30,0,200,10,1,8,5,2,0,1,true,true,false,SawnOffDoubleBarrelShotgunShoot,200,200,30,34,25,70,0,3,3,9,2,40,4,6,1,2,0,doublebarrelshotgunsawn,Single,base:shotgun_shells,nil,true,false,false,true,false,false,true",
	),
	(
		"HuntingRifle",
		"1.2,2,0.61,40,0.95,1,1,0.3,30,4,5,0,200,10,1,2,3,0.5,0.5,1,true,true,false,MSR788Shoot,170,200,60,23,25,50,1,2,10,1,0,20,4,6,1,4,0,boltactionnomag,Single,base:bullets_308,nil,true,true,true,false,false,true,false",
	),
	(
		"JS14_Rifle",
		"1,1.6,0.61,30,0.9,1,2,0.3,20,4,5,0,200,10,1,4,3,0.5,0.5,1,true,true,false,JS14Shoot,150,35,40,15,25,45,2,2,10,1,0,2,4,6,1,20,0,boltaction,Single,base:bullets_556,Base.JS14_Clip,true,false,true,false,false,true,false",
	),
	(
		"JS3T_Shotgun",
		"1.5,2.2,0.61,12,0.9,1,9,0.8,70,12,30,0,200,10,1,8,5,2,0,1,true,true,false,JS2000ShotgunShoot,200,200,40,28,25,65,2,3,8,9,1,20,4,10,1,7,0,shotgun,Single,base:shotgun_shells,nil,true,true,true,false,false,false,true",
	),
	(
		"L92_Carbine",
		"1,1.6,0.61,24,0.95,1,1,0.3,20,4,5,0,200,10,1,2,3,0.5,0.5,1,true,true,false,L92Shoot,120,75,50,12,25,50,1,2,10,1,0,12,4,6,1,10,0,leveraction,Single,base:bullets_357,nil,true,true,true,false,false,false,false",
	),
	(
		"L94_Rifle",
		"1.2,2,0.61,30,0.95,1,1,0.3,25,4,5,0,200,10,1,2,3,0.5,0.5,1,true,true,false,L94Shoot,160,200,40,20,25,50,1,2,10,1,0,16,4,6,1,6,0,leveraction,Single,base:bullets_3030,nil,true,true,true,false,false,true,false",
	),
	(
		"MSR7T_Rifle",
		"1.2,2,0.61,40,0.95,1,1,0.3,35,4,5,0,200,10,1,2,3,0.5,0.5,1,true,true,false,MSR788Shoot,170,200,65,21,25,50,1,2,10,1,0,20,4,6,1,4,0,boltactionnomag,Single,base:bullets_308,nil,true,true,true,false,false,true,false",
	),
	(
		"Pistol",
		"0.6,1,0.61,15,0.95,1,1,0.3,20,4,5,0,200,10,1,2,3,0.5,0.5,1,false,true,false,M9Shoot,100,30,25,12,30,50,1,2,6,1,0,5,4,6,1,15,15,handgun,nil,base:bullets_9mm,Base.9mmClip,true,false,true,false,false,false,false",
	),
	(
		"Pistol2",
		"0.9,1.2,0.61,12,0.95,1,1,0.3,20,4,5,0,200,10,1,2,3,0.5,0.5,1,false,true,false,M1911Shoot,70,50,25,15,30,50,1,2,6,1,0,7,4,6,1,7,15,handgun,nil,base:bullets_45,Base.45Clip,true,false,true,false,false,false,false",
	),
	(
		"Pistol3",
		"1,1.6,0.61,17,0.95,1,1,0.3,20,4,5,0,200,10,1,2,3,0.5,0.5,1,false,true,false,DesertEagleShoot,120,75,25,17,30,50,1,2,6,1,0,9,4,6,1,8,15,handgun,nil,base:bullets_44,Base.44Clip,true,false,true,false,false,false,false",
	),
	(
		"Revolver",
		"0.95,1.4,0.61,12,0.95,1,1,0.3,20,4,5,0,200,10,1,2,3,0.5,0.5,1,false,true,false,M625Shoot,100,65,25,16,30,50,0,2,6,1,0,9,4,6,1,6,15,revolver,nil,base:bullets_357,nil,true,false,false,false,true,false,false",
	),
	(
		"Revolver_CapGun",
		"0,0,0.61,0.6,0.95,1,1,0.3,0,0,0,0,200,10,1,0,0,0.5,0.5,1,false,true,false,CapGunRevolverShoot,30,15,25,11,30,0,0,2,5,1,0,0,0,0,1,8,0,revolver,nil,base:cap_gun_cap,nil,true,false,false,false,true,false,false",
	),
	(
		"Revolver_Long",
		"1,1.6,0.61,18,0.95,1,1,0.3,20,4,5,0,200,10,1,2,3,0.5,0.5,1,false,true,false,MagnumShoot,120,75,25,17,30,50,0,2,6.5,1,0,12,4,6,1,6,15,revolver,nil,base:bullets_44,nil,true,false,false,false,true,false,false",
	),
	(
		"Revolver_Short",
		"0.5,0.8,0.61,8,0.95,1,1,0.3,20,4,5,0,200,10,1,2,3,0.5,0.5,1,false,true,false,M36Shoot,60,25,25,11,30,50,0,2,5,1,0,5,4,6,1,5,0,revolver,nil,base:bullets_38,nil,true,false,false,false,true,false,false",
	),
	(
		"Rifle_CapGun",
		"0,0,0.61,0.6,0.95,1,1,0,0,0,0,0,200,10,1,0,0,0.5,0.5,1,true,true,false,CapGunRifleShoot,30,15,50,17,25,0,0,2,10,1,0,0,0,0,1,8,0,boltactionnomag,nil,base:cap_gun_cap,nil,true,false,false,false,false,false,false",
	),
	(
		"Shotgun",
		"1.5,2.2,0.61,12,0.9,1,9,0.8,70,12,30,0,200,10,1,8,5,2,0,1,true,true,false,JS2000ShotgunShoot,200,200,40,30,25,65,2,3,8,9,1,20,4,10,1,5,0,shotgun,Single,base:shotgun_shells,nil,true,true,true,false,false,false,true",
	),
	(
		"ShotgunSawnoff",
		"1.3,2,0.61,10,0.9,1,9,0.9,50,10,30,0,200,10,1,8,5,2,2,1,true,true,false,SawnOffJS2000ShotgunShoot,200,250,35,30,25,70,2,3,3,9,1.5,20,4,6,1,5,6,shotgun,Single,base:shotgun_shells,nil,true,true,true,false,false,false,true",
	),
	(
		"TrapperCarbine",
		"1,1.4,0.61,20,0.95,1,1,0.3,22,4,5,0,180,10,1,2,3,0.5,0.5,1,true,true,false,TrapperCarbineShoot,70,50,35,12,25,50,2,2,10,1,0,8,4,6,1,7,0,boltaction,Single,base:bullets_45,Base.45Clip,true,false,true,false,false,false,false",
	),
	(
		"VarmintRifle",
		"1,1.6,0.61,30,0.95,1,1,0.3,20,4,5,0,200,10,1,2,3,0.5,0.5,1,true,true,false,MSR700Shoot,150,200,50,17,25,50,1,2,10,1,0,15,4,6,1,5,0,boltactionnomag,Single,base:bullets_556,nil,true,true,true,false,false,true,false",
	),
];

/// Five melee weapons (`weapon_table.py melee`).
const MELEE: [(&str, &str); 5] = [
	(
		"BaseballBat",
		"0.8,1.1,0.61,1.25,0.75,1,2,0.5,40,2,5,1,20,15,1,2,1,3,3,1,true,false,true,BaseballBatSwing",
	),
	("Axe", "0.8,2,0.61,1.2,0.72,1,2,0.3,20,5,35,35,35,13,1,2,3,3,3,1,true,false,true,AxeSwing"),
	(
		"KitchenKnife",
		"0.3,0.7,0.61,0.9,0.65,1,1,0.01,25,4,1,0,2,10,1,0,4,2,2,1,false,false,true,KitchenKnifeSwing",
	),
	(
		"Machete",
		"2,3,0.61,1.23,0.7,1,2,0.3,20,5,10,10,25,13,1,2,2,4,4,1,false,false,true,MacheteSwing",
	),
	(
		"Sledgehammer",
		"2,3,0.7,1.35,0.8,1,3,1,20,2,40,10,40,10,4,3,3,2,4,0.9,true,false,true,SledgehammerSwing",
	),
];

/// Three thrown items (`weapon_table.py thrown`).
const THROWN: [(&str, &str); 3] = [
	(
		"Aerosolbomb",
		"0,0,0,10,1,1,0,1,20,0,1,0,10,1,1,0,2,1.5,1.5,1,false,false,true,AerosolBombThrow",
	),
	("PipeBomb", "0,0,0,10,1,1,0,1,20,0,1,0,10,1,1,1,2,1.5,1.5,1,false,false,true,PipeBombThrow"),
	(
		"Molotov",
		"0,0,0,8,1,1,0,1,20,0,1,0,10,1,1,1,2,1.5,1.5,1,false,false,true,MolotovCocktailThrow",
	),
];

/// The answers of `getters` for the item of `full_type`, joined by commas: numbers to four digits, the rest as text, nothing as `nil`.
fn answers(
	engine: &Engine,
	full_type: &str,
	getters: &str,
) -> String {
	let source = format!(
		"local w = instanceItem('Base.{full_type}')
		 local out = {{}}
		 for name in string.gmatch('{getters}', '[^,]+') do
			 assert(w[name], name)
			 local v = w[name](w)
			 if type(v) == 'number' then v = string.format('%.4g', v) end
			 out[#out + 1] = tostring(v)
		 end
		 return table.concat(out, ',')"
	);
	let results =
		engine.lua.eval(&source, "=weapon-answers").unwrap_or_else(|e| panic!("{full_type}: {e}"));
	results.into_iter().next().and_then(|value| value.as_text()).expect("a text")
}

fn check_rows(
	rows: &[(&str, &str)],
	getters: &str,
) {
	let Ok(inputs) = Inputs::with_items() else {
		eprintln!("skipped: the install's item scripts are not available");
		return;
	};
	let engine = engine(&inputs).expect("the engine starts");
	for (full_type, expected) in rows {
		assert_eq!(answers(&engine, full_type, getters), *expected, "{full_type}");
	}
}

#[test]
fn the_22_guns_answer_their_script() {
	check_rows(&GUNS, &format!("{SHARED_GETTERS},{GUN_GETTERS}"));
}

#[test]
fn five_melee_weapons_answer_their_script() {
	check_rows(&MELEE, SHARED_GETTERS);
}

#[test]
fn three_thrown_items_answer_their_script() {
	check_rows(&THROWN, SHARED_GETTERS);
}

/// The Lua results of `source` as one text.
fn run(source: &str) -> Option<String> {
	let Ok(inputs) = Inputs::with_items() else {
		eprintln!("skipped: the install's item scripts are not available");
		return None;
	};
	let engine = engine(&inputs).expect("the engine starts");
	let results = engine.lua.eval(source, "=weapon-state").unwrap_or_else(|e| panic!("{e}"));
	results.into_iter().next().and_then(|value| value.as_text())
}

#[test]
fn a_chamber_holds_a_round_only_on_a_gun_with_one() {
	let Some(seen) = run("local function chamber(full)
			 local g = instanceItem(full)
			 g:setRoundChambered(true)
			 g:setSpentRoundChambered(true)
			 return tostring(g:isRoundChambered()) .. '/' .. tostring(g:isSpentRoundChambered())
		 end
		 return chamber('Base.Pistol') .. ' ' .. chamber('Base.Revolver') .. ' ' .. chamber('Base.DoubleBarrelShotgun')")
	else {
		return;
	};
	assert_eq!(seen, "true/true false/false false/false");
}

#[test]
fn the_spent_cases_of_a_drum_are_held_between_zero_and_its_capacity() {
	let Some(seen) = run("local g = instanceItem('Base.Revolver')
		 local out = { g:getSpentRoundCount() }
		 for _, n in ipairs({ 3, 9, -4 }) do g:setSpentRoundCount(n); out[#out + 1] = g:getSpentRoundCount() end
		 return table.concat(out, ',')")
	else {
		return;
	};
	assert_eq!(seen, "0,3,6,0");
}

#[test]
fn a_magazine_goes_only_into_a_gun_that_names_a_magazine_type() {
	let Some(seen) = run("local function clip(full)
			 local g = instanceItem(full)
			 g:setContainsClip(true)
			 return tostring(g:isContainsClip())
		 end
		 return clip('Base.Pistol') .. ' ' .. clip('Base.Revolver') .. ' ' .. clip('Base.HuntingRifle')")
	else {
		return;
	};
	assert_eq!(seen, "true false false");
}

#[test]
fn the_rounds_of_a_gun_are_the_items_own_count() {
	let Some(seen) = run("local g = instanceItem('Base.Pistol')
		 local before = g:getCurrentAmmoCount()
		 g:setCurrentAmmoCount(7)
		 return before .. ',' .. g:getCurrentAmmoCount() .. ',' .. g:getMaxAmmo()")
	else {
		return;
	};
	assert_eq!(seen, "0,7,15");
}

#[test]
fn a_gun_with_two_fire_modes_cycles_and_the_others_keep_theirs() {
	let Some(seen) = run("local function modes(full)
			 local g = instanceItem(full)
			 local out = { tostring(g:getFireMode()), tostring(g:isSelectFire()) }
			 g:cycleFireMode()
			 out[#out + 1] = tostring(g:getFireMode())
			 g:cycleFireMode()
			 out[#out + 1] = tostring(g:getFireMode())
			 return table.concat(out, '/')
		 end
		 return modes('Base.AssaultRifle') .. ' ' .. modes('Base.HuntingRifle') .. ' ' .. modes('Base.Pistol')")
	else {
		return;
	};
	assert_eq!(seen, "Auto/true/Single/Auto Single/false/Single/Single nil/false/nil/nil");
}

#[test]
fn a_jam_is_set_and_cleared() {
	let Some(seen) = run("local g = instanceItem('Base.Pistol')
		 local out = { tostring(g:isJammed()) }
		 g:setJammed(true)
		 out[#out + 1] = tostring(g:isJammed())
		 g:setJammed(false)
		 out[#out + 1] = tostring(g:isJammed())
		 return table.concat(out, ',')")
	else {
		return;
	};
	assert_eq!(seen, "false,true,false");
}

#[test]
fn the_condition_runs_from_zero_to_the_scripts_maximum_and_zero_is_broken() {
	let Some(seen) = run("local g = instanceItem('Base.Axe')
		 local out = { g:getCondition(), g:getConditionMax(), tostring(g:isBroken()) }
		 g:setCondition(99)
		 out[#out + 1] = g:getCondition()
		 g:setCondition(-3)
		 out[#out + 1] = g:getCondition()
		 out[#out + 1] = tostring(g:isBroken())
		 return table.concat(out, ',')")
	else {
		return;
	};
	assert_eq!(seen, "13,13,false,13,0,true");
}

#[test]
fn a_new_axe_has_a_sharp_edge_and_a_whole_head_and_a_bat_has_neither() {
	let Some(seen) = run("local function wear(full)
			 local w = instanceItem(full)
			 return table.concat({ tostring(w:hasSharpness()), w:getSharpness(), tostring(w:isDull()), tostring(w:hasHeadCondition()),
				 w:getHeadCondition(), w:getHeadConditionMax(), w:getHaveBeenRepaired(), tostring(w:isSharpenable()) }, ',')
		 end
		 return wear('Base.Axe') .. ' ' .. wear('Base.KitchenKnife') .. ' ' .. wear('Base.BaseballBat')")
	else {
		return;
	};
	assert_eq!(
		seen,
		"true,1,false,true,13,13,0,true true,1,false,false,0,0,0,true false,1,false,false,0,0,0,false"
	);
}

#[test]
fn sharpness_cannot_exceed_the_share_of_the_head_that_is_left() {
	let Some(seen) = run("local w = instanceItem('Base.Axe')
		 w:setHeadCondition(5)
		 w:setSharpness(0.9)
		 local out = { string.format('%.3f', w:getMaxSharpness()), string.format('%.3f', w:getSharpness()) }
		 w:setSharpness(0.1)
		 out[#out + 1] = string.format('%.3f', w:getSharpness())
		 out[#out + 1] = tostring(w:isDull())
		 w:setHeadCondition(0)
		 out[#out + 1] = w:getCondition()
		 return table.concat(out, ',')")
	else {
		return;
	};
	assert_eq!(seen, "0.385,0.385,0.100,true,0");
}

#[test]
fn the_repair_count_is_kept() {
	let Some(seen) = run("local w = instanceItem('Base.BaseballBat')
		 w:setHaveBeenRepaired(2)
		 return w:getHaveBeenRepaired()")
	else {
		return;
	};
	assert_eq!(seen, "2");
}

#[test]
fn a_gun_with_no_parts_answers_none_and_a_mounted_part_is_found_by_its_type() {
	let Ok(inputs) = Inputs::with_items() else {
		eprintln!("skipped: the install's item scripts are not available");
		return;
	};
	let engine = engine(&inputs).expect("the engine starts");
	let catalog = &inputs.item_data.as_ref().expect("the scripts").catalog;
	let (gun, scope) = {
		let mut world = engine.world.borrow_mut();
		let mut items = world.items_mut();
		let mut make =
			|full: &str| items.create_item(catalog.get(full).expect("the script exists"), catalog);
		(make("Base.HuntingRifle"), make("Base.x4Scope"))
	};
	let (gun_value, scope_value) = (item_value(&engine, gun), item_value(&engine, scope));
	let probe = engine
		.lua
		.load(
			"local gun, scope = ...
			 local out = { gun:getAllWeaponParts():size(), tostring(gun:getWeaponPart('Scope')) }
			 return table.concat(out, ',')",
			"=parts-before",
		)
		.expect("the probe loads");
	let before = probe.call(&[gun_value.clone(), scope_value.clone()]).expect("the probe runs");
	assert_eq!(before[0].as_text().as_deref(), Some("0,nil"));
	engine
		.world
		.borrow_mut()
		.items_mut()
		.item_mut(gun)
		.weapon_mut()
		.expect("a weapon")
		.mount_part(scope);
	let probe = engine
		.lua
		.load(
			"local gun, scope = ...
			 local found = gun:getWeaponPart('Scope')
			 return gun:getAllWeaponParts():size() .. ',' .. found:getType() .. ',' .. tostring(gun:getWeaponPart('Sling'))",
			"=parts-after",
		)
		.expect("the probe loads");
	let after = probe.call(&[gun_value, scope_value]).expect("the probe runs");
	assert_eq!(after[0].as_text().as_deref(), Some("1,x4Scope,nil"));
}

/// The Lua object that stands for an item of the world.
fn item_value(
	engine: &Engine,
	item: ItemId,
) -> Value {
	let world = engine.host.world().expect("the world");
	let pz_lua::Return::Object {
		bits,
		class,
	} = engine.host.object(&world, Target::Item(item))
	else {
		panic!("an item is an object");
	};
	engine.lua.make_object(bits, &class).expect("the object is made")
}
