//! The error type of `pz-core`.

use std::fmt;

/// Something a core helper was asked to do that has no valid answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreError {
    /// A random draw was asked for in a range that holds no value (`low` above `high`).
    EmptyRange { low: i64, high: i64 },
    /// A duration or time value was negative or not a finite number.
    InvalidDuration(String),
    /// An id sequence has handed out every id its index type can hold.
    IdsExhausted,
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CoreError::EmptyRange { low, high } => write!(f, "empty range: {low} is above {high}"),
            CoreError::InvalidDuration(text) => write!(f, "invalid duration: {text}"),
            CoreError::IdsExhausted => write!(f, "no ids left in this sequence"),
        }
    }
}

impl std::error::Error for CoreError {}
