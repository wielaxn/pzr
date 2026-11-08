//! Chaos orders: the systems of a stage in a random order that the plan allows, for tests that look for a hidden channel.
//!
//! A plan leaves many pairs of systems unordered because they touch nothing in common. If the state ever depends on which of
//! two such systems ran first, a declaration is missing; running the stage in any valid order and comparing the state with the
//! serial run's finds it. [`Runner::tick_in_orders`](crate::Runner::tick_in_orders) runs a real app in the orders made here, and
//! the generated schedules of the tests use the same orders.

use crate::graph::StagePlan;

/// A small seeded generator (xorshift64*): a chaos run must be repeatable.
pub struct Chaos(u64);

impl Chaos {
	/// A generator for this seed (0 is made 1).
	pub fn new(seed: u64) -> Self {
		Self(seed.max(1))
	}

	fn next(&mut self) -> u64 {
		self.0 ^= self.0 >> 12;
		self.0 ^= self.0 << 25;
		self.0 ^= self.0 >> 27;
		self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
	}

	fn below(
		&mut self,
		n: usize,
	) -> usize {
		(self.next() % n as u64) as usize
	}

	fn shuffle(
		&mut self,
		items: &mut [u32],
	) {
		for i in (1..items.len()).rev() {
			items.swap(i, self.below(i + 1));
		}
	}
}

/// How a chaotic tick picks the order of a stage's systems.
#[derive(Clone, Copy, Debug)]
pub enum Disorder {
	/// Any topological order of the plan's edges.
	AnyValidOrder,
	/// The plan's waves in order, each wave's systems shuffled.
	ShuffledWaves,
}

impl Disorder {
	/// The order of the stage's systems (node numbers) for one tick.
	pub fn order(
		self,
		plan: &StagePlan,
		chaos: &mut Chaos,
	) -> Vec<u32> {
		match self {
			Disorder::AnyValidOrder => random_valid_order(plan, chaos),
			Disorder::ShuffledWaves => shuffled_waves(plan, chaos),
		}
	}
}

/// Repeatedly picks any system whose predecessors have all run.
pub fn random_valid_order(
	plan: &StagePlan,
	chaos: &mut Chaos,
) -> Vec<u32> {
	let mut successors: Vec<Vec<u32>> = vec![Vec::new(); plan.n];
	let mut waiting = vec![0u32; plan.n];
	for &(a, b) in &plan.edges {
		successors[a as usize].push(b);
		waiting[b as usize] += 1;
	}
	let mut ready: Vec<u32> = (0..plan.n as u32).filter(|&i| waiting[i as usize] == 0).collect();
	let mut order = Vec::with_capacity(plan.n);
	while !ready.is_empty() {
		let next = ready.swap_remove(chaos.below(ready.len()));
		order.push(next);
		for &after in &successors[next as usize] {
			waiting[after as usize] -= 1;
			if waiting[after as usize] == 0 {
				ready.push(after);
			}
		}
	}
	order
}

/// The waves in order, the systems of each wave shuffled.
pub fn shuffled_waves(
	plan: &StagePlan,
	chaos: &mut Chaos,
) -> Vec<u32> {
	let mut order = Vec::with_capacity(plan.n);
	for wave in &plan.waves {
		let mut wave = wave.clone();
		chaos.shuffle(&mut wave);
		order.extend(wave);
	}
	order
}
