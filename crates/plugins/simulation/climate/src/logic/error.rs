//! What can go wrong when the clock is given a value it cannot hold.

use std::fmt;

/// A request the clock cannot carry out.
#[derive(Debug, Clone, PartialEq)]
pub enum ClockError {
	/// A day length must be a positive number of real minutes.
	InvalidDayLength(f64),
}

impl fmt::Display for ClockError {
	fn fmt(
		&self,
		f: &mut fmt::Formatter<'_>,
	) -> fmt::Result {
		match self {
			ClockError::InvalidDayLength(minutes) => {
				write!(f, "a day of {minutes} real minutes is not a day length")
			}
		}
	}
}

impl std::error::Error for ClockError {}
