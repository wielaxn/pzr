//! Calls on weapons and on wearable items: script numbers, the jam check and where an item is worn.

use pz_items::inventory::ItemId;

use crate::scenario::run::Run;
use crate::scenario::value::Value;

type Answer = Option<Result<Value, String>>;

fn text_or_nil(text: Option<&str>) -> Value {
	text.map_or(Value::Nil, |text| Value::Text(text.to_owned()))
}

impl Run<'_> {
	/// Weapon calls answer `None` for an item or a function that is not theirs.
	pub fn weapon_call(
		&mut self,
		item: ItemId,
		function: &str,
		args: &[Value],
	) -> Answer {
		if let Some(answer) = self.weapon_script_call(item, function) {
			return Some(answer);
		}
		let weapon = self.world.items().item(item).weapon()?.clone();
		Some(match function {
			"getCriticalChance" => Ok(Value::float(weapon.script.critical_chance)),
			"getJamGunChance" => Ok(Value::float(weapon.script.jam_chance)),
			"isTwoHandWeapon" => Ok(Value::Bool(weapon.script.two_handed)),
			"isAlwaysKnockdown" => Ok(Value::Bool(weapon.script.always_knockdown)),
			"isJammed" => Ok(Value::Bool(weapon.jammed)),
			"setJammed" => args
				.first()
				.ok_or_else(|| "setJammed needs a flag".to_owned())
				.and_then(Value::as_bool)
				.map(|jammed| {
					if let Some(state) = self.world.items_mut().item_mut(item).weapon_mut() {
						state.jammed = jammed;
					}
					Value::Nil
				}),
			"checkJam" => self.check_jam(item, args),
			_ => return None,
		})
	}

	/// The calls that read the item's script, whether or not it is a weapon.
	fn weapon_script_call(
		&self,
		item: ItemId,
		function: &str,
	) -> Answer {
		let store = self.world.items();
		match function {
			"getBodyLocation" => Some(Ok(text_or_nil(store.item(item).body_location()))),
			"canBeEquipped" => Some(Ok(text_or_nil(store.item(item).equip_location()))),
			_ => None,
		}
	}

	fn check_jam(
		&mut self,
		item: ItemId,
		args: &[Value],
	) -> Result<Value, String> {
		let racking = args.get(1).ok_or("checkJam needs the racking flag")?.as_bool()?;
		self.world.check_jam(self.player, item, racking).map(Value::Bool).map_err(|e| e.to_string())
	}
}
