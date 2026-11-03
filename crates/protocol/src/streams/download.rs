//! Reassembling a data set sent in parts (spec L4.1).

use std::collections::BTreeMap;

use crate::messages::downloads::DownloadContent;

/// The parts of one data set received so far.
#[derive(Debug, Clone, Default)]
pub struct DownloadParts {
    announced_total: i32,
    parts: BTreeMap<i32, Vec<u8>>,
}

/// A data set joined from its parts, with the checks the capture analysis reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssembledDownload {
    /// The parts' bytes in offset order.
    pub bytes: Vec<u8>,
    /// The total the server announced.
    pub announced: i32,
    /// Parts that did not start where the previous one ended.
    pub gaps: usize,
}

impl AssembledDownload {
    /// True when no part is out of place and the length matches the announced total.
    pub fn is_complete(&self) -> bool {
        self.gaps == 0 && usize::try_from(self.announced) == Ok(self.bytes.len())
    }
}

impl DownloadParts {
    /// An empty collection.
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes one download message. Whole-data and other messages are ignored; a part replaces an earlier part with
    /// the same offset, and the announced total is the latest one.
    pub fn add(&mut self, content: &DownloadContent) {
        if let DownloadContent::Part {
            total,
            offset,
            data,
        } = content
        {
            self.announced_total = *total;
            self.parts.insert(*offset, data.clone());
        }
    }

    /// Joins the parts in offset order.
    pub fn assemble(&self) -> AssembledDownload {
        let mut bytes = Vec::new();
        let mut gaps = 0;
        let mut expected_offset = 0i64;
        for (&offset, data) in &self.parts {
            if i64::from(offset) != expected_offset {
                gaps += 1;
            }
            bytes.extend_from_slice(data);
            expected_offset = i64::from(offset) + data.len() as i64;
        }
        AssembledDownload {
            bytes,
            announced: self.announced_total,
            gaps,
        }
    }
}
