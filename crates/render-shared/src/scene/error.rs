//! Why a scene file could not be read.

use std::fmt;

/// A scene file that is not valid JSON or holds a value of the wrong kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneError {
    pub message: String,
}

impl SceneError {
    pub fn new(message: impl Into<String>) -> SceneError {
        SceneError {
            message: message.into(),
        }
    }

    /// The same error with the file it came from in front.
    pub fn in_file(self, file: &str) -> SceneError {
        SceneError::new(format!("{file}: {}", self.message))
    }
}

impl fmt::Display for SceneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for SceneError {}
