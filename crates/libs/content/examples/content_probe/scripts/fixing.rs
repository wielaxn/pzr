//! Fixing lines (spec fixing.md F10, F12; README `fixing`).

use pz_content::LoadedScripts;
use pz_data_items::fixings::{Fixer, FixerSkill, Fixing};

use crate::dump::{nested, number, text};
use pz_probe_kit::ordered::Json;

use super::{Props, identity_props, line, prop};

const KIND: &str = "fixing";
const OBJECT_TYPE: &str = "Fixing";
const FIXER_CLASS: &str = "zombie.scripting.objects.Fixing$Fixer";
const SKILL_CLASS: &str = "zombie.scripting.objects.Fixing$FixerSkill";
const FIXING_LIST_SEPARATOR: &str = ";";

pub fn lines(loaded: &LoadedScripts) -> Vec<String> {
	let catalog = &loaded.fixings;
	catalog
		.fixings
		.iter()
		.enumerate()
		.map(|(order, fixing)| {
			let name = &fixing.identity.name;
			let fixes = fixes_texts(fixing, &|item: &str| {
				catalog
					.fixes_for(item)
					.map(|found| found.iter().map(|f| f.identity.name.clone()).collect())
					.unwrap_or_default()
			});
			line(KIND, name, order, props(fixing), vec![prop("fixes", fixes)])
		})
		.collect()
}

fn props(fixing: &Fixing) -> Props {
	let mut props = identity_props(&fixing.identity, OBJECT_TYPE);
	props.extend([
		prop(
			"getConditionModifier",
			number(f64::from(fixing.condition_modifier)),
		),
		prop("getName", text(&fixing.identity.name)),
		prop("getFixers", fixers(&fixing.fixers)),
	]);
	if let Some(global) = &fixing.global_item {
		props.push(prop("getGlobalItem", fixer(global)));
	}
	if let Some(required) = &fixing.required_items {
		let items: Vec<Json> = required.iter().map(|i| text(i)).collect();
		props.push(prop("getRequiredItem", Json::array(items)));
	}
	props
}

fn fixers(list: &[Fixer]) -> Json {
	Json::array(list.iter().map(fixer).collect::<Vec<_>>())
}

fn fixer(fixer: &Fixer) -> Json {
	let mut props = vec![
		prop("getFixerName", text(&fixer.item)),
		prop("getNumberOfUse", number(f64::from(fixer.uses))),
	];
	if let Some(skills) = &fixer.skills {
		let list: Vec<Json> = skills.iter().map(skill).collect();
		props.push(prop("getFixerSkills", Json::array(list)));
	}
	nested(FIXER_CLASS, props)
}

fn skill(skill: &FixerSkill) -> Json {
	nested(
		SKILL_CLASS,
		vec![
			prop("getSkillLevel", number(f64::from(skill.level))),
			prop("getSkillName", text(&skill.skill_name)),
		],
	)
}

/// F10: for each required item, `<item>=<names of the fixings that repair it, joined by ;>`.
fn fixes_texts(fixing: &Fixing, fixes_for: &dyn Fn(&str) -> Vec<String>) -> Json {
	let texts: Vec<Json> = fixing
		.required_items
		.iter()
		.flatten()
		.map(|item| {
			let names = fixes_for(item).join(FIXING_LIST_SEPARATOR);
			Json::text(format!("{item}={names}"))
		})
		.collect();
	Json::array(texts)
}
