//! A simulated one-way link: each datagram put in comes out after a delay, not at all, or twice, by a rule.
#![allow(dead_code)]

use std::collections::VecDeque;

use pz_net::Millis;

/// A one-way pipe that applies a rule to each datagram: how many copies arrive, and after how long.
pub struct Pipe {
	in_flight: VecDeque<(Millis, Vec<u8>)>,
	sent: u64,
	rule: fn(u64) -> Vec<Millis>,
}

impl Pipe {
	pub fn new(rule: fn(u64) -> Vec<Millis>) -> Self {
		Self {
			in_flight: VecDeque::new(),
			sent: 0,
			rule,
		}
	}

	pub fn put(
		&mut self,
		now: Millis,
		datagram: Vec<u8>,
	) {
		for delay in (self.rule)(self.sent) {
			self.in_flight.push_back((now + delay, datagram.clone()));
		}
		self.sent += 1;
	}

	pub fn take_due(
		&mut self,
		now: Millis,
	) -> Vec<Vec<u8>> {
		let (due, later): (Vec<_>, Vec<_>) =
			self.in_flight.drain(..).partition(|(at, _)| *at <= now);
		self.in_flight = later.into();
		due.into_iter().map(|(_, d)| d).collect()
	}
}

pub fn clean(_: u64) -> Vec<Millis> {
	vec![1]
}

/// Loses about a third of the datagrams, delivers about an eighth twice, and delays about a tenth by 30 ms so they
/// are overtaken. The pattern comes from a hash of the datagram's position, so it does not line up with resends.
pub fn rough(n: u64) -> Vec<Millis> {
	let roll = (n.wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 58) as u32;
	match roll {
		0..=20 => vec![],
		21..=28 => vec![1, 4],
		29..=34 => vec![30],
		_ => vec![1],
	}
}
