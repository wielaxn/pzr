//! A local date and time and the shapes the logs write it in.

/// A local date and time to the millisecond.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalStamp {
	pub year: i32,
	pub month: u32,
	pub day: u32,
	pub hour: u32,
	pub minute: u32,
	pub second: u32,
	pub millisecond: u32,
}

impl LocalStamp {
	/// `YYYY-MM-DD_HH-MM`: the start stamp of the `Logs/` file names and folders (spec LG18).
	pub fn file_stamp(&self) -> String {
		format!(
			"{:04}-{:02}-{:02}_{:02}-{:02}",
			self.year, self.month, self.day, self.hour, self.minute
		)
	}

	/// `YYYY-MM-DD_HH-MM-SS`: the stamp of the native files, which are never emptied, so two starts in one minute differ.
	pub fn file_stamp_with_seconds(&self) -> String {
		format!("{}-{:02}", self.file_stamp(), self.second)
	}

	/// `[dd-mm-yy HH:mm:ss.SSS] `: the front of a DebugLog line, with its trailing space (spec LG12).
	pub fn line_prefix(&self) -> String {
		format!(
			"[{:02}-{:02}-{:02} {:02}:{:02}:{:02}.{:03}] ",
			self.day,
			self.month,
			self.year.rem_euclid(100),
			self.hour,
			self.minute,
			self.second,
			self.millisecond
		)
	}

	/// `dd-MM-yyyy HH:mm:ss`: the start date line of the banner (spec LG24).
	pub fn banner_date(&self) -> String {
		format!(
			"{:02}-{:02}-{:04} {:02}:{:02}:{:02}",
			self.day, self.month, self.year, self.hour, self.minute, self.second
		)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const STAMP: LocalStamp = LocalStamp {
		year: 2026,
		month: 11,
		day: 11,
		hour: 23,
		minute: 0,
		second: 59,
		millisecond: 109,
	};

	#[test]
	fn the_file_stamp_has_the_stock_shape() {
		assert_eq!(STAMP.file_stamp(), "2026-11-11_23-00");
	}

	#[test]
	fn the_line_prefix_has_a_two_digit_year() {
		assert_eq!(STAMP.line_prefix(), "[11-11-26 23:00:59.109] ");
	}

	#[test]
	fn the_banner_date() {
		assert_eq!(STAMP.banner_date(), "11-11-2026 23:00:59");
	}
}
