//! What one moodle panel keeps between frames: a slot for every kind of moodle, the order of the shown ones and the blink (spec/ui/body-and-moodles.md BM1 to BM5).

use super::moodle_blink::MoodleBlink;
use super::moodle_kind::{MOODLE_KIND_COUNT, MoodleKind};
use super::moodle_levels::MoodleLevels;
use super::moodle_slot::MoodleSlot;
use super::moodle_slot_order::in_slot_order;

/// The gap between two slots, besides the icon size (BM1).
pub const SLOT_GAP: f32 = 10.0;
/// Food Eaten shows only from this level (BM1).
const FOOD_EATEN_SHOWN_FROM: u8 = 3;

/// The icon sizes the option `moodleSize` 1 to 6 stands for (BM1).
const ICON_SIZES: [u32; 6] = [32, 48, 64, 80, 96, 128];

/// The icon size in pixels of an option value; a value outside 1 to 6 gives the smallest.
pub fn icon_size_of_option(option: i64) -> u32 {
	usize::try_from(option - 1)
		.ok()
		.and_then(|at| ICON_SIZES.get(at))
		.copied()
		.unwrap_or(ICON_SIZES[0])
}

/// The level the panel shows for a kind: its level, except Food Eaten below 3, which has no slot.
pub fn shown_level(
	kind: MoodleKind,
	level: u8,
) -> u8 {
	if kind == MoodleKind::FoodEaten && level < FOOD_EATEN_SHOWN_FROM {
		0
	} else {
		level
	}
}

/// One panel's slots.
#[derive(Clone, Debug)]
pub struct MoodlePanelState {
	pub slots: [MoodleSlot; MOODLE_KIND_COUNT],
	/// The kinds that have a slot, top to bottom.
	pub order: Vec<MoodleKind>,
	pub blink: MoodleBlink,
}

impl Default for MoodlePanelState {
	fn default() -> Self {
		MoodlePanelState {
			slots: [MoodleSlot::default(); MOODLE_KIND_COUNT],
			order: Vec::new(),
			blink: MoodleBlink::default(),
		}
	}
}

impl MoodlePanelState {
	/// One update of the panel over the levels of its character: the slots take their levels, the shown ones are put in order, slide toward their places and
	/// wiggle less.
	pub fn update(
		&mut self,
		levels: &MoodleLevels,
		icon_size: u32,
		frame_rate_lock: f32,
	) {
		for kind in MoodleKind::ALL {
			self.slots[kind.index()].show_level(shown_level(kind, levels.level(kind)));
		}
		let shown =
			MoodleKind::ALL.into_iter().filter(|kind| self.slots[kind.index()].level > 0).collect();
		self.order = in_slot_order(shown);
		let step = SLOT_GAP + icon_size as f32;
		for (place, kind) in self.order.iter().enumerate() {
			self.slots[kind.index()].slide_toward(place as f32 * step);
		}
		for slot in &mut self.slots {
			slot.weaken_wiggle(frame_rate_lock);
		}
	}

	/// The kind whose slot holds the vertical offset `down` below the panel's top, when it holds one (BM6).
	pub fn kind_at(
		&self,
		down: f32,
		icon_size: u32,
	) -> Option<MoodleKind> {
		if down < 0.0 {
			return None;
		}
		let place = (down / (SLOT_GAP + icon_size as f32)).floor() as usize;
		self.order.get(place).copied()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn levels(set: &[(MoodleKind, u8)]) -> MoodleLevels {
		let mut levels = MoodleLevels::default();
		for (kind, level) in set {
			levels.set(*kind, *level);
		}
		levels
	}

	// ledger: ui.body.moodle.layout.001
	// spec BM1: a moodle shows from level 1, Food Eaten from 3; the slots take the stock's order whatever the order the levels were set in.
	#[test]
	fn the_panel_shows_the_levels_above_zero_in_the_stocks_order() {
		let mut panel = MoodlePanelState::default();
		let set = levels(&[
			(MoodleKind::Pain, 1),
			(MoodleKind::Bleeding, 4),
			(MoodleKind::FoodEaten, 2),
			(MoodleKind::Injured, 1),
			(MoodleKind::Sick, 2),
		]);
		panel.update(&set, 32, 60.0);
		assert_eq!(
			panel.order,
			vec![MoodleKind::Injured, MoodleKind::Sick, MoodleKind::Bleeding, MoodleKind::Pain]
		);
		panel.update(&levels(&[(MoodleKind::FoodEaten, 3)]), 32, 60.0);
		assert_eq!(panel.order, vec![MoodleKind::FoodEaten]);
	}

	// ledger: ui.body.moodle.layout.001
	// spec BM1, BM6: the slots are 10 + icon size apart; the pointer's slot is the offset over that step, none beyond the used slots.
	#[test]
	fn the_pointer_finds_the_slot_by_the_step() {
		let mut panel = MoodlePanelState::default();
		panel.update(&levels(&[(MoodleKind::Bleeding, 1), (MoodleKind::Pain, 1)]), 32, 60.0);
		assert_eq!(panel.kind_at(0.0, 32), Some(MoodleKind::Bleeding));
		assert_eq!(panel.kind_at(41.9, 32), Some(MoodleKind::Bleeding));
		assert_eq!(panel.kind_at(42.0, 32), Some(MoodleKind::Pain));
		assert_eq!(panel.kind_at(84.0, 32), None);
		assert_eq!(panel.kind_at(-1.0, 32), None);
	}

	#[test]
	fn the_option_names_the_icon_size() {
		assert_eq!(icon_size_of_option(1), 32);
		assert_eq!(icon_size_of_option(3), 64);
		assert_eq!(icon_size_of_option(6), 128);
		assert_eq!(icon_size_of_option(0), 32);
	}
}
