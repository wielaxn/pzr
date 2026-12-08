//! A meal eaten at Hunger 0 starts the Food Eaten timer of the body (spec player-danger DG11 (6), P4.6). The foods are the install's own
//! scripts; the test is skipped without them.

mod scenario;

use std::sync::{Arc, OnceLock};

use pz_actors::body_health::body_state::BodyHealth;
use pz_actors::headless::{CharacterHost, HostSetup};
use pz_actors::stats::{BodyStats, Stat};
use pz_actors::{CharacterSpec, SimOptions};
use pz_items::environment::ItemEnvironment;
use scenario::install_inputs;

fn scripts() -> Option<Arc<ItemEnvironment>> {
	static SCRIPTS: OnceLock<Option<Arc<ItemEnvironment>>> = OnceLock::new();
	SCRIPTS
		.get_or_init(|| install_inputs().ok().and_then(|inputs| inputs.item_data))
		.clone()
}

/// The timer after the character, at `hunger`, ate the whole of `food` (cooked or raw).
fn timer_after_eating(food: &str, cooked: bool, hunger: f64) -> Option<f32> {
	let setup = HostSetup {
		options: SimOptions::default(),
		item_data: Some(scripts()?),
		..HostSetup::default()
	};
	let mut host = CharacterHost::new(31, setup);
	let character = host.spawn_character(CharacterSpec::default());
	host.change_part(character, |stats: &mut BodyStats| {
		stats.set(Stat::Hunger, hunger)
	})
	.unwrap();
	let item = host.instance_item(food).expect("the food exists");
	host.items_mut()
		.item_mut(item)
		.food_mut()
		.expect("a food")
		.set_cooked(cooked);
	host.eat(character, item, 1.0).unwrap();
	Some(host.part::<BodyHealth>(character).unwrap().food_eaten_timer)
}

// ledger: sim.danger.food.timer.001
// spec P4.6: at Hunger 0 a raw burger sets 3,250, a cooked burger 8,450, a cooked steak 11,000 (the cap), a raw steak nothing; a burger at
// Hunger 0.5 nothing. Other foods were not measured and set nothing.
#[test]
fn a_meal_at_hunger_zero_sets_the_timer_the_stock_read() {
	if scripts().is_none() {
		eprintln!("skipped: the install's item scripts are not available");
		return;
	}
	let read = |food, cooked, hunger| timer_after_eating(food, cooked, hunger).unwrap();
	assert_eq!(read("Base.Burger", false, 0.0), 3_250.0);
	assert_eq!(read("Base.Burger", true, 0.0), 8_450.0);
	assert_eq!(read("Base.Steak", true, 0.0), 11_000.0);
	assert_eq!(read("Base.Steak", false, 0.0), 0.0);
	assert_eq!(read("Base.Burger", false, 0.5), 0.0);
	assert_eq!(read("Base.Apple", false, 0.0), 0.0);
}
