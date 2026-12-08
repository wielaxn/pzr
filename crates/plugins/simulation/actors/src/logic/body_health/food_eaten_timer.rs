//! The Food Eaten timer a meal sets (spec player-danger DG11 (6), P4.6): while it runs the body gains health.

use pz_items::food::Bite;

/// P4.6: eating at Hunger 0 sets the timer to this times the food's hunger value.
const TIMER_PER_HUNGER: f32 = 13_000.0;
/// P4.6: a cooked food's timer is this many times as long.
const COOKED_FACTOR: f32 = 2.6;
/// P4.6: the timer is at most this long (a cooked steak: 13,520 held to it).
const LONGEST_TIMER: f32 = 11_000.0;
/// P4.6: the foods the stock was measured with. A raw burger set 3,250, a cooked burger 8,450, a cooked steak 11,000, a raw steak 0.
const BURGER: &str = "Base.Burger";
const STEAK: &str = "Base.Steak";

/// Whether the stock's timer was measured to be set by this food in this state.
fn is_measured_to_set_the_timer(food_type: &str, cooked: bool) -> bool {
	match food_type {
		BURGER => true,
		STEAK => cooked,
		_ => false,
	}
}

/// P4.6: the timer a bite of `food_type` sets, when the character ate it at Hunger 0; `None` when the bite sets nothing. The food's hunger
/// value is the whole food's at creation, not what a script set after (a burger set to -0.9 still set 3,250); a bite of part of the food
/// sets that share of it (not measured: `sim.danger.foodtimer.share.001`).
// pzr:dev D1725 only the foods the stock was measured with set the Food Eaten timer (a burger raw or cooked, a cooked steak); which other foods do is not known, so no other food sets it
pub fn food_eaten_timer(food_type: &str, bite: &Bite, hunger_before_eating: f64) -> Option<f32> {
	if hunger_before_eating > 0.0 || !is_measured_to_set_the_timer(food_type, bite.cooked) {
		return None;
	}
	let cooked_factor = if bite.cooked { COOKED_FACTOR } else { 1.0 };
	Some((TIMER_PER_HUNGER * bite.base_hunger * bite.share * cooked_factor).min(LONGEST_TIMER))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn bite(cooked: bool, base_hunger: f32) -> Bite {
		Bite {
			share: 1.0,
			hunger: -base_hunger,
			thirst: 0.0,
			stress: 0.0,
			endurance: 0.0,
			boredom: 0.0,
			unhappiness: 0.0,
			fatigue: 0.0,
			calories: 0.0,
			carbohydrates: 0.0,
			lipids: 0.0,
			proteins: 0.0,
			poison: 0.0,
			pain: 0.0,
			food_sickness: 0.0,
			rotten: None,
			is_tobacco: false,
			cooked,
			base_hunger,
		}
	}

	// ledger: sim.danger.food.timer.001
	// spec P4.6: a raw burger (hunger 0.25) sets 3,250, a cooked one 8,450, a cooked steak (0.40) 11,000 (13,520 held to the cap), a raw steak
	// 0, a burger eaten at Hunger 0.5 nothing. Foods other than these were not measured and set nothing: the timer's rule for them is unknown.
	#[test]
	fn the_measured_meals_set_the_measured_timers() {
		assert_eq!(
			food_eaten_timer(BURGER, &bite(false, 0.25), 0.0),
			Some(3_250.0)
		);
		assert_eq!(
			food_eaten_timer(BURGER, &bite(true, 0.25), 0.0),
			Some(8_450.0)
		);
		assert_eq!(
			food_eaten_timer(STEAK, &bite(true, 0.40), 0.0),
			Some(11_000.0)
		);
		assert_eq!(food_eaten_timer(STEAK, &bite(false, 0.40), 0.0), None);
		assert_eq!(food_eaten_timer(BURGER, &bite(false, 0.25), 0.5), None);
		assert_eq!(
			food_eaten_timer("Base.Apple", &bite(false, 0.20), 0.0),
			None
		);
	}

	// spec P4.6: a burger whose current hunger a script set to -0.9 still sets 3,250 and 8,450: the timer reads the food's own hunger value.
	#[test]
	fn the_timer_does_not_follow_the_current_hunger_of_the_food() {
		let mut raw = bite(false, 0.25);
		raw.hunger = -0.9;
		assert_eq!(food_eaten_timer(BURGER, &raw, 0.0), Some(3_250.0));
		let mut cooked = bite(true, 0.25);
		cooked.hunger = -0.9;
		assert_eq!(food_eaten_timer(BURGER, &cooked, 0.0), Some(8_450.0));
	}
}
