//! The error type of `pz-data`.

use std::fmt;
use std::path::PathBuf;

/// A problem reading install data. Problems inside one script (a bad value, an unclosed block) are not errors of
/// the whole load: they are reported as [`crate::items::LoadProblem`]s and loading continues, as in the game.
#[derive(Debug)]
pub enum DataError {
    /// A file or directory of the install could not be read.
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    /// A script source root does not exist or is not a directory.
    MissingScriptRoot(PathBuf),
}

impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DataError::Io { path, source } => write!(f, "cannot read {}: {source}", path.display()),
            DataError::MissingScriptRoot(path) => {
                write!(f, "script folder {} does not exist", path.display())
            }
        }
    }
}

impl std::error::Error for DataError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            DataError::Io { source, .. } => Some(source),
            DataError::MissingScriptRoot(_) => None,
        }
    }
}
