//! The watch that finds the loot page showing a list the rule does not give for the square the player stands on.

use std::collections::VecDeque;

use super::observation::Observed;

/// Milliseconds on one square before a list that differs from the rule's counts as stale: more than the page's tick (100 ms) and what a refresh takes.
const STALE_AFTER_MS: f64 = 400.0;
/// The frames kept before a stale list, to be told with it.
pub const TRAIL_FRAMES: usize = 60;

/// What stayed wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
	/// The page lists other containers than the rule gives.
	List,
	/// The page shows a container of the map that the rule no longer gives (the header kept the name of a container the player walked away from).
	Selection,
}

/// A list or a selection that stayed wrong.
#[derive(Debug, Clone)]
pub struct Stale {
	pub kind: Kind,
	pub frame: u64,
	pub ms: f64,
	pub square: String,
	pub page: String,
	pub rule: String,
	/// The last frames before the stale list was told, each `frame ms observation`.
	pub trail: Vec<String>,
	/// How long it lasted in milliseconds, once it ended; 0 while it still stands.
	pub lasted_ms: f64,
	pub ended_by: String,
	/// The page was already wrong on the frame it became open (a page opened later starts stale).
	pub wrong_when_opened: bool,
}

/// Watches the observations of the frames, in order.
#[derive(Default)]
pub struct StaleWatch {
	square: String,
	since_ms: f64,
	trail: VecDeque<String>,
	open: Option<usize>,
	open_selection: Option<usize>,
	selection_since_ms: f64,
	found: Vec<Stale>,
	was_open: bool,
	wrong_at_open: bool,
}

impl StaleWatch {
	/// Takes the observation of a frame.
	pub fn look(&mut self, frame: u64, ms: f64, text: &str) {
		self.trail.push_back(format!("{frame} {ms:.1} {text}"));
		if self.trail.len() > TRAIL_FRAMES {
			self.trail.pop_front();
		}
		let Some(seen) = Observed::parse(text) else {
			self.end_open(ms, "the character was gone");
			self.square.clear();
			return;
		};
		let is_open = seen.state == "open";
		self.look_at_selection(frame, ms, &seen, is_open);
		if seen.square != self.square {
			self.end_open(ms, "the player left the square");
			self.square = seen.square.to_owned();
			self.since_ms = ms;
		}
		if is_open && !self.was_open {
			self.since_ms = ms;
			self.wrong_at_open = seen.page != seen.rule;
		}
		self.was_open = is_open;
		if !is_open {
			self.end_open(ms, "the page was closed");
			return;
		}
		let wrong = seen.page != seen.rule;
		if !wrong {
			self.end_open(ms, "the page caught up");
		} else if self.open.is_none() && ms - self.since_ms >= STALE_AFTER_MS {
			self.found.push(Stale {
				kind: Kind::List,
				frame,
				ms,
				square: seen.square.to_owned(),
				page: seen.page.to_owned(),
				rule: seen.rule.to_owned(),
				trail: self.trail.iter().cloned().collect(),
				lasted_ms: 0.0,
				ended_by: String::new(),
				wrong_when_opened: self.wrong_at_open,
			});
			self.open = Some(self.found.len() - 1);
		}
	}

	/// The page shows a container of the map: the rule must still give it (the page's own refresh drops a container the player can no longer reach).
	fn look_at_selection(&mut self, frame: u64, ms: f64, seen: &Observed<'_>, is_open: bool) {
		let shown = seen.open.split_once('@').filter(|(_, square)| *square != "-").map(|(kind, square)| format!("{kind}@{square}:"));
		let wrong = is_open && shown.as_ref().is_some_and(|prefix| !seen.rule.split(';').any(|entry| entry.starts_with(prefix.as_str())));
		if !wrong {
			if let Some(index) = self.open_selection.take() {
				let stale = &mut self.found[index];
				stale.lasted_ms = ms - stale.ms;
				stale.ended_by = "the page showed a container it may show".to_owned();
			}
			self.selection_since_ms = ms;
		} else if self.open_selection.is_none() && ms - self.selection_since_ms >= STALE_AFTER_MS {
			self.found.push(Stale {
				kind: Kind::Selection,
				frame,
				ms,
				square: seen.square.to_owned(),
				page: seen.open.to_owned(),
				rule: seen.rule.to_owned(),
				trail: self.trail.iter().cloned().collect(),
				lasted_ms: 0.0,
				ended_by: String::new(),
				wrong_when_opened: false,
			});
			self.open_selection = Some(self.found.len() - 1);
		}
	}

	fn end_open(&mut self, ms: f64, why: &str) {
		if let Some(index) = self.open.take() {
			let stale = &mut self.found[index];
			stale.lasted_ms = ms - stale.ms;
			stale.ended_by = why.to_owned();
		}
	}

	/// The stale lists found so far, the first one first.
	pub fn found(&self) -> &[Stale] {
		&self.found
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn observation(square: &str, page: &str, rule: &str) -> String {
		format!("1 1 0|{square}|S|{square}|S|open|{page}|{rule}|nil@-")
	}

	#[test]
	fn a_list_that_differs_for_a_while_on_one_square_is_stale_and_ends_when_the_page_catches_up() {
		let mut watch = StaleWatch::default();
		for frame in 0..40u64 {
			let ms = frame as f64 * 16.0;
			let page = if frame < 30 { "" } else { "shelves@1,1" };
			watch.look(frame, ms, &observation("1,2,0", page, "shelves@1,1"));
		}
		let found = watch.found();
		assert_eq!(found.len(), 1);
		assert_eq!(found[0].ended_by, "the page caught up");
		assert!(found[0].lasted_ms > 0.0 && found[0].trail.len() <= TRAIL_FRAMES);
	}

	#[test]
	fn a_difference_shorter_than_the_pages_tick_is_not_stale() {
		let mut watch = StaleWatch::default();
		for frame in 0..10u64 {
			watch.look(frame, frame as f64 * 16.0, &observation("1,2,0", "", "shelves@1,1"));
		}
		for frame in 10..20u64 {
			watch.look(frame, frame as f64 * 16.0, &observation("1,2,0", "shelves@1,1", "shelves@1,1"));
		}
		assert!(watch.found().is_empty());
	}
}
