//! The player's bite reaction on the install's data (spec player-danger DG2, DG9; player-states PS11): the state the reaction variables lead to,
//! its clip by side, and how many updates it lasts against the clip's length.

mod support;

use pz_actors::zombie_attack::side::AttackSide;
use pz_animation::ClipStore;
use pz_animation::logic::bite_reaction::start_bite_reaction;
use pz_animation::logic::player_variables::player_defaults;
use support::{Rig, media};

const UPDATES_PER_SECOND: f64 = 60.0;
/// The updates the gate allows between the clip's length and the state's.
const UPDATES_OF_SLACK: f64 = 1.0;
/// The updates to wait for the state to be entered, and the most it may last.
const UPDATES_TO_ENTER: u32 = 12;
const MOST_UPDATES: u32 = 400;

/// The clip, the node's speed and the blend of the bite reaction node of a side for a player with nothing in the hands.
fn node_of(
	media: &std::path::Path,
	side: AttackSide,
) -> (String, f64) {
	let file = match side {
		AttackSide::Front => "Bite.xml",
		AttackSide::Behind => "BiteFromBehind.xml",
		AttackSide::Left => "BiteFromRight.xml",
		AttackSide::Right => "BiteFromLeft.xml",
	};
	let text =
		std::fs::read_to_string(media.join("AnimSets/player/hitreaction-bite/1handed").join(file))
			.expect("the node file");
	let value = |tag: &str| {
		text.split(&format!("<{tag}>"))
			.nth(1)
			.and_then(|rest| rest.split('<').next())
			.map(str::to_owned)
	};
	// A node that extends the plain bite node takes its speed from it.
	let parent =
		std::fs::read_to_string(media.join("AnimSets/player/hitreaction-bite/1handed/Bite.xml"))
			.expect("the bite node");
	let parent_speed = parent
		.split("<m_SpeedScale>")
		.nth(1)
		.and_then(|rest| rest.split('<').next())
		.and_then(|text| text.parse().ok());
	let speed =
		value("m_SpeedScale").and_then(|text| text.parse().ok()).or(parent_speed).unwrap_or(1.0);
	(value("m_AnimName").expect("a clip name"), speed)
}

// ledger: sim.danger.death.chain.001
// spec DG9: from each side the machine enters `hitreaction-bite`, stays for the clip's length at the node's speed within one update, and
// returns to `idle`; no variable it sets is the knock-down.
#[test]
fn each_side_plays_its_clip_for_its_length_and_never_knocks_down() {
	let Some(media) = media() else {
		return;
	};
	for side in [AttackSide::Front, AttackSide::Behind, AttackSide::Left, AttackSide::Right] {
		let mut rig = Rig::new(&media, &["player"], &["Bob"]);
		let actor = rig.spawn("player", player_defaults());
		let (clip, speed) = node_of(&media, side);
		let length = f64::from(
			rig.runner
				.resources
				.read::<ClipStore>()
				.expect("clips")
				.duration(&clip)
				.expect("the clip is in the install"),
		);
		start_bite_reaction(&mut rig.variables(actor), side, false);
		let mut entered = None;
		let mut left = None;
		for update in 0..MOST_UPDATES {
			rig.tick();
			let inside = rig.state(actor).0.starts_with("hitreaction-bite");
			match (entered, inside) {
				(None, true) => entered = Some(update),
				(Some(_), false) if left.is_none() => left = Some(update),
				_ => {}
			}
			assert!(
				!rig.variables(actor).flag("bKnockedDown"),
				"{side:?}: a bite does not knock down"
			);
			if left.is_some() {
				break;
			}
		}
		let (entered, left) =
			(entered.expect("it entered the state"), left.expect("it left the state"));
		assert!(entered < UPDATES_TO_ENTER, "{side:?} entered after {entered}");
		let lasted = f64::from(left - entered);
		let expected = length / speed * UPDATES_PER_SECOND;
		assert!(
			(lasted - expected).abs() <= UPDATES_OF_SLACK,
			"{side:?}: {lasted} updates against {expected} ({clip}, {length} s at {speed})"
		);
		assert_eq!(rig.state(actor).0, "idle", "{side:?}");
	}
}

// ledger: sim.danger.crawler.bite.001
// spec DG9 (P2.5, P3.3): a crawler's bite plays the clip of the `hitreaction-crawlerBite` state for its length at the node's speed, at any side,
// and ends back in `idle`.
#[test]
fn a_crawlers_bite_plays_the_crawler_bite_clip_at_every_side() {
	let Some(media) = media() else {
		return;
	};
	let node = std::fs::read_to_string(
		media.join("AnimSets/player/hitreaction-crawlerBite/CrawlerBite.xml"),
	)
	.expect("the crawler bite node");
	let value = |tag: &str| {
		node.split(&format!("<{tag}>")).nth(1).and_then(|rest| rest.split('<').next()).map(str::to_owned)
	};
	let clip = value("m_AnimName").expect("a clip name");
	let speed: f64 = value("m_SpeedScale").and_then(|text| text.parse().ok()).expect("a speed");
	for side in [AttackSide::Front, AttackSide::Behind, AttackSide::Left, AttackSide::Right] {
		let mut rig = Rig::new(&media, &["player"], &["Bob"]);
		let actor = rig.spawn("player", player_defaults());
		let length = f64::from(
			rig.runner
				.resources
				.read::<ClipStore>()
				.expect("clips")
				.duration(&clip)
				.expect("the clip is in the install"),
		);
		start_bite_reaction(&mut rig.variables(actor), side, true);
		let (mut entered, mut left) = (None, None);
		for update in 0..MOST_UPDATES {
			rig.tick();
			let state = rig.state(actor).0;
			assert!(!state.starts_with("hitreaction-bite"), "{side:?}: the plain bite state was entered");
			match (entered, state.starts_with("hitreaction-crawlerBite")) {
				(None, true) => entered = Some(update),
				(Some(_), false) if left.is_none() => left = Some(update),
				_ => {}
			}
			if left.is_some() {
				break;
			}
		}
		let (entered, left) =
			(entered.expect("it entered the crawler bite state"), left.expect("it left it"));
		assert!(entered < UPDATES_TO_ENTER, "{side:?} entered after {entered}");
		let expected = length / speed * UPDATES_PER_SECOND;
		let lasted = f64::from(left - entered);
		assert!((lasted - expected).abs() <= UPDATES_OF_SLACK, "{side:?}: {lasted} against {expected}");
		assert_eq!(rig.state(actor).0, "idle", "{side:?}");
	}
}
