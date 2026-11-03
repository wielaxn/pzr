//! The Lua, script and animation checksum exchange (id 0, spec L5).

use crate::error::{ProtocolError, Result};
use crate::fields::Flag;
use crate::reader::Reader;
use crate::writer::Writer;

const KIND_TOTALS: u16 = 1;
const KIND_GROUP_DIGESTS: u16 = 2;
const KIND_FILE_DIGESTS: u16 = 3;
const KIND_ERROR: u16 = 4;

/// One file's digest inside a file-digest report (spec L5.5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileDigest {
    /// Path of the file.
    pub path: String,
    /// Digest bytes, at most 255.
    pub digest: Vec<u8>,
}

/// The client's checksum report (spec L5.1, L5.3, L5.5, L5.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChecksumReport {
    /// Kind 1: three digests as 32-character hexadecimal strings.
    Totals {
        /// Digest of the Lua files.
        lua: String,
        /// Digest of the script files.
        script: String,
        /// Digest of the animation files.
        animation: String,
    },
    /// Kind 2: one digest per file group from `first_group` to `last_group` inclusive (spec L5.3, source only).
    GroupDigests {
        /// First group number.
        first_group: u16,
        /// Last group number.
        last_group: u16,
        /// Digest bytes of each group in the range.
        digests: Vec<Vec<u8>>,
    },
    /// Kind 3: the digests of the files of one group (spec L5.5, source only).
    FileDigests {
        /// Group number.
        group: u16,
        /// The files.
        files: Vec<FileDigest>,
    },
    /// Kind 4: an error text.
    Error(String),
}

/// The server's checksum verdict (spec L5.2, L5.4, L5.6, L5.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChecksumVerdict {
    /// Kind 1: whether each of the three digests matched.
    Totals {
        /// Lua files match.
        lua_ok: Flag,
        /// Script files match.
        script_ok: Flag,
        /// Animation files match.
        animation_ok: Flag,
    },
    /// Kind 2: whether one group matched (spec L5.4, source only).
    GroupMatch {
        /// Group number.
        group: u16,
        /// Match result.
        matches: Flag,
    },
    /// Kind 3: one differing file (spec L5.6, source only).
    FileMismatch {
        /// Group number.
        group: u16,
        /// File path.
        path: String,
        /// 1 differs, 2 not on the server, 3 not on the client.
        reason: u8,
    },
    /// Kind 4: an error text.
    Error(String),
}

fn unsupported_kind(kind: u16) -> ProtocolError {
    ProtocolError::UnsupportedVariant {
        what: "checksum kind",
        value: u32::from(kind),
    }
}

/// Number of groups from `first` to `last` inclusive; a range that runs backwards holds none.
fn group_count(first: u16, last: u16) -> usize {
    if last < first {
        0
    } else {
        usize::from(last - first) + 1
    }
}

impl ChecksumReport {
    /// Reads the report.
    pub fn read(r: &mut Reader) -> Result<Self> {
        match r.u16()? {
            KIND_TOTALS => Ok(Self::Totals {
                lua: r.string()?,
                script: r.string()?,
                animation: r.string()?,
            }),
            KIND_GROUP_DIGESTS => {
                let (first_group, last_group) = (r.u16()?, r.u16()?);
                let digests = r.list(group_count(first_group, last_group), |r| {
                    let length = usize::from(r.u16()?);
                    Ok(r.take(length)?.to_vec())
                })?;
                Ok(Self::GroupDigests {
                    first_group,
                    last_group,
                    digests,
                })
            }
            KIND_FILE_DIGESTS => {
                let group = r.u16()?;
                let count = usize::from(r.u16()?);
                let files = r.list(count, |r| {
                    let path = r.string()?;
                    let length = usize::from(r.u8()?);
                    Ok(FileDigest {
                        path,
                        digest: r.take(length)?.to_vec(),
                    })
                })?;
                Ok(Self::FileDigests { group, files })
            }
            KIND_ERROR => Ok(Self::Error(r.string()?)),
            other => Err(unsupported_kind(other)),
        }
    }

    /// Writes the report.
    pub fn write(&self, w: &mut Writer) {
        match self {
            Self::Totals {
                lua,
                script,
                animation,
            } => {
                w.u16(KIND_TOTALS);
                w.string(lua);
                w.string(script);
                w.string(animation);
            }
            Self::GroupDigests {
                first_group,
                last_group,
                digests,
            } => {
                w.u16(KIND_GROUP_DIGESTS);
                w.u16(*first_group);
                w.u16(*last_group);
                for digest in digests {
                    w.count_u16(digest.len(), "group digest");
                    w.bytes(digest);
                }
            }
            Self::FileDigests { group, files } => {
                w.u16(KIND_FILE_DIGESTS);
                w.u16(*group);
                w.count_u16(files.len(), "file digests");
                for file in files {
                    w.string(&file.path);
                    w.count_u8(file.digest.len(), "file digest");
                    w.bytes(&file.digest);
                }
            }
            Self::Error(text) => {
                w.u16(KIND_ERROR);
                w.string(text);
            }
        }
    }
}

impl ChecksumVerdict {
    /// Reads the verdict.
    pub fn read(r: &mut Reader) -> Result<Self> {
        match r.u16()? {
            KIND_TOTALS => Ok(Self::Totals {
                lua_ok: r.flag()?,
                script_ok: r.flag()?,
                animation_ok: r.flag()?,
            }),
            KIND_GROUP_DIGESTS => Ok(Self::GroupMatch {
                group: r.u16()?,
                matches: r.flag()?,
            }),
            KIND_FILE_DIGESTS => Ok(Self::FileMismatch {
                group: r.u16()?,
                path: r.string()?,
                reason: r.u8()?,
            }),
            KIND_ERROR => Ok(Self::Error(r.string()?)),
            other => Err(unsupported_kind(other)),
        }
    }

    /// Writes the verdict.
    pub fn write(&self, w: &mut Writer) {
        match self {
            Self::Totals {
                lua_ok,
                script_ok,
                animation_ok,
            } => {
                w.u16(KIND_TOTALS);
                w.flag(*lua_ok);
                w.flag(*script_ok);
                w.flag(*animation_ok);
            }
            Self::GroupMatch { group, matches } => {
                w.u16(KIND_GROUP_DIGESTS);
                w.u16(*group);
                w.flag(*matches);
            }
            Self::FileMismatch {
                group,
                path,
                reason,
            } => {
                w.u16(KIND_FILE_DIGESTS);
                w.u16(*group);
                w.string(path);
                w.u8(*reason);
            }
            Self::Error(text) => {
                w.u16(KIND_ERROR);
                w.string(text);
            }
        }
    }
}
