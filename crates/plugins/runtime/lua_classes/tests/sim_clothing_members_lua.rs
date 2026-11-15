//! What a piece of clothing answers that the inventory's item menu and the worn-clothing tooltip read (task WEAR-LIVE): the colour of an item, the script
//! numbers with their defaults, the flags, the blood locations, `moduleDotType` and the parts of a body. The expected values are the stock's
//! (`tests/oracle/items/s1_item_look.lua`, `s1_clothing_getters.lua`, golden runs `s1_item_look` and `s1_clothing_getters`). Skipped without the install.

mod sim_lua;

use sim_lua::{Inputs, engine};

fn run(source: &str) -> Option<String> {
	let Ok(inputs) = Inputs::with_items() else {
		eprintln!("skipped: the install's item scripts are not available");
		return None;
	};
	let engine = engine(&inputs).expect("the engine starts");
	let results = engine.lua.eval(source, "=clothing-members").unwrap_or_else(|e| panic!("{e}"));
	results.into_iter().next().and_then(|value| value.as_text())
}

#[test]
fn an_item_has_a_colour_object_each_time_and_set_color_changes_it_alone() {
	let Some(seen) = run("local item = instanceItem('Base.Jacket_Black')
		 local info = item:getColorInfo()
		 local first = table.concat({ info:getR(), info:getG(), info:getB(), info:getA() }, ',')
		 info:setRGB(0.9, 0.9, 0.9)
		 local again = item:getColorInfo():getR()
		 item:setColor(Color.new(0.1, 0.2, 0.3, 0.4))
		 local set = string.format('%.2f', item:getColorInfo():getA())
		 return first .. ' ' .. again .. ' ' .. set .. ' ' .. item:getColorRed() .. ' ' .. tostring(item:getColor())")
	else {
		return;
	};
	assert_eq!(seen, "1,1,1,1 1 0.40 1 Color (0.1,0.2,0.3,0.4)");
}

#[test]
fn a_garment_answers_its_script_numbers_and_the_defaults_of_the_ones_it_leaves_out() {
	let Some(seen) = run("local function numbers(full)
			 local c = instanceItem(full)
			 return table.concat({ string.format('%.2f', c:getInsulation()), c:getCombatSpeedModifier(), c:getRunSpeedModifier(), c:getStompPower(), c:getNeckProtectionModifier(), c:getChanceToFall(),
				 c:getHolesNumber(), c:getBloodlevel(), c:getTemperature() }, ',')
		 end
		 return numbers('Base.Tshirt_DefaultTEXTURE_TINT') .. ' ' .. string.format('%.2f', instanceItem('Base.AthleticCup'):getDiscomfortModifier()) .. ' ' .. tostring(instanceItem('Base.AthleticCup'):getBreakSound())")
	else {
		return;
	};
	let (plain, rest) = seen.split_once(' ').expect("two parts");
	assert_eq!(plain, "0.20,1,1,1,1,0,0,0,0");
	// the stock's 0.1 of the script is 0.08 and the 0.2 is 0.16 (fitted); the break sound is the script's text
	assert_eq!(rest, "0.16 ArmourBreakSportsPadding");
}

#[test]
fn the_flags_of_a_garment_follow_its_script() {
	let Some(seen) = run("local function flags(full)
			 local c = instanceItem(full)
			 return table.concat({ tostring(c:IsClothing()), tostring(c:getCanHaveHoles()), tostring(c:isCosmetic()), tostring(c:isWet()), tostring(c:isTwoHandWeapon()), tostring(c:canBe3DRender()) }, ',')
		 end
		 return flags('Base.Jacket_Black') .. ' ' .. flags('Base.WristWatch_Left_ClassicBlack') .. ' ' .. flags('Base.MakeUp_Crow')")
	else {
		return;
	};
	let mut kinds = seen.split(' ');
	assert_eq!(kinds.next(), Some("true,true,false,false,false,true"));
	// a watch is a piece of clothing too
	assert!(kinds.next().is_some_and(|watch| watch.starts_with("true,")));
	// a make-up is no model
	assert!(kinds.next().is_some_and(|make_up| make_up.ends_with(",false")));
}

#[test]
fn the_blood_locations_of_an_item_are_the_script_words() {
	let Some(seen) = run("local function words(full)
			 local list = instanceItem(full):getBloodClothingType()
			 if not list then return 'nil' end
			 local out = {}
			 for i = 0, list:size() - 1 do out[#out + 1] = tostring(list:get(i)) end
			 return list:size() .. ':' .. table.concat(out, ',')
		 end
		 return words('Base.Jacket_Black') .. ' ' .. words('Base.Dress_Long') .. ' ' .. words('Base.Hammer')")
	else {
		return;
	};
	assert_eq!(seen, "1:Jacket 2:Trousers,Shirt nil");
}

#[test]
fn module_dot_type_puts_the_module_in_front_of_a_type_without_one() {
	let Some(seen) = run("return table.concat({ moduleDotType('Base', 'Axe'), moduleDotType('Base', 'Mod.Axe'), moduleDotType('', 'Axe'), moduleDotType('Base', ''),
			 tostring(moduleDotType('Base', nil)), tostring(moduleDotType(nil, 'Axe')) }, ' ')")
	else {
		return;
	};
	assert_eq!(seen, "Base.Axe Mod.Axe .Axe Base. nil null.Axe");
}

#[test]
fn a_healthy_body_part_has_full_health_and_no_injury() {
	let Some(seen) = run("local player = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), 10781, 9769, 0)
		 local part = player:getBodyDamage():getBodyPart(BodyPartType.Hand_R)
		 return table.concat({ part:getHealth(), tostring(part:HasInjury()), tostring(part:bandaged()), part:getBleedingTime(), part:getFractureTime(), part:getSplintFactor() }, ',')")
	else {
		return;
	};
	assert_eq!(seen, "100,false,false,0,0,0");
}
