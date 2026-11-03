//! Large server data in parts (id 43, spec L4).

use crate::error::{ProtocolError, Result};
use crate::reader::Reader;
use crate::writer::Writer;

/// Message type 1: request (client to server).
pub const TYPE_REQUEST: u8 = 1;
/// Message type 2: all the data in one message.
pub const TYPE_FULL_DATA: u8 = 2;
/// Message type 3: one part of the data.
pub const TYPE_PART_DATA: u8 = 3;
/// Message type 4: part acknowledgement (client to server).
pub const TYPE_PART_ACK: u8 = 4;

/// Data set 0: connection details (spec L4).
pub const DATA_SET_CONNECTION_DETAILS: u8 = 0;

/// Client to server: a request, an acknowledgement, or the echo of a finished download. Only two bytes (spec L4.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataRequest {
    /// One of the `TYPE_` values.
    pub kind: u8,
    /// Which data set (0 to 5).
    pub data_set: u8,
}

impl DataRequest {
    /// Reads the request.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            kind: r.u8()?,
            data_set: r.u8()?,
        })
    }

    /// Writes the request.
    pub fn write(&self, w: &mut Writer) {
        w.u8(self.kind);
        w.u8(self.data_set);
    }
}

/// Server to client: data for a data set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataDownload {
    /// Which data set (0 to 5).
    pub data_set: u8,
    /// The payload.
    pub content: DownloadContent,
}

/// What a download message carries (spec L4.1, L4.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DownloadContent {
    /// Type 2: the whole data set (used under 1,024 bytes).
    Whole(Vec<u8>),
    /// Type 3: one part (at most 1,024 bytes).
    Part {
        /// Length of the whole data set.
        total: i32,
        /// Where this part starts.
        offset: i32,
        /// The part's bytes.
        data: Vec<u8>,
    },
    /// Any other type: only the type byte is decoded.
    Other {
        /// The type byte.
        kind: u8,
    },
}

impl DataDownload {
    /// Reads the message.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let kind = r.u8()?;
        let data_set = r.u8()?;
        let content = match kind {
            TYPE_FULL_DATA => DownloadContent::Whole(r.rest().to_vec()),
            TYPE_PART_DATA => {
                let total = r.i32()?;
                let offset = r.i32()?;
                let length = r.count_i32()?;
                DownloadContent::Part {
                    total,
                    offset,
                    data: r.take(length)?.to_vec(),
                }
            }
            kind => DownloadContent::Other { kind },
        };
        Ok(Self { data_set, content })
    }

    /// Writes the message.
    pub fn write(&self, w: &mut Writer) {
        match &self.content {
            DownloadContent::Whole(data) => {
                w.u8(TYPE_FULL_DATA);
                w.u8(self.data_set);
                w.bytes(data);
            }
            DownloadContent::Part {
                total,
                offset,
                data,
            } => {
                w.u8(TYPE_PART_DATA);
                w.u8(self.data_set);
                w.i32(*total);
                w.i32(*offset);
                w.count_i32(data.len(), "download part");
                w.bytes(data);
            }
            DownloadContent::Other { kind } if matches!(*kind, TYPE_FULL_DATA | TYPE_PART_DATA) => {
                w.reject(ProtocolError::InvalidValue(
                    "download type 2 and 3 carry data",
                ))
            }
            DownloadContent::Other { kind } => {
                w.u8(*kind);
                w.u8(self.data_set);
            }
        }
    }
}
