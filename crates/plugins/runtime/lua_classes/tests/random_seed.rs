//! The seed of the host's random generator: the draws follow the seed, and a host seeded with another host's state goes on with its draws.

#[allow(dead_code, reason = "the shared fixture also holds the helpers other tests use")]
mod support;

use support::fixture;

const DRAWS: &str = "local out = {} for i = 1, 8 do out[i] = tostring(ZombRand(1000000)) end return table.concat(out, ',')";

#[test]
fn the_same_seed_draws_the_same_numbers_and_another_seed_draws_others() {
	let first = fixture();
	first.api.host().seed_random(7);
	let again = fixture();
	again.api.host().seed_random(7);
	let other = fixture();
	other.api.host().seed_random(8);
	assert_eq!(first.text(DRAWS), again.text(DRAWS));
	assert_ne!(first.text(DRAWS), other.text(DRAWS));
}

#[test]
fn a_host_seeded_with_the_state_of_another_goes_on_with_its_draws() {
	let old = fixture();
	old.api.host().seed_random(99);
	old.text(DRAWS);
	let next = fixture();
	next.api.host().seed_random(old.api.host().random_state());
	assert_eq!(old.text(DRAWS), next.text(DRAWS));
}
