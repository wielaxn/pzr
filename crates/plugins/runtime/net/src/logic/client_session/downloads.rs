//! The data sets the server sends in parts after login (id 43, spec L4): connection details (set 0), then the sets
//! 1 to 5 the client asks for. Set 0 is kept so the connection details can be decoded; the others are counted.

use std::collections::BTreeMap;

use pz_protocol::messages::downloads::{
	DATA_SET_CONNECTION_DETAILS, DataDownload, DownloadContent,
};
use pz_protocol::streams::DownloadParts;

/// After this many bytes of one set the client confirms receipt so the server sends more (spec L4.3, source only,
/// and the bot's rule).
const BYTES_BETWEEN_PART_ACKS: usize = 204_800;

/// What taking one download message changed.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DownloadUpdate {
	/// The set that this message completed.
	pub completed: Option<u8>,
	/// The set the server is waiting on a part acknowledgement for.
	pub acknowledge: Option<u8>,
}

#[derive(Debug, Default)]
struct SetProgress {
	total: Option<usize>,
	received: usize,
	next_acknowledgement_at: usize,
	complete: bool,
	/// Parts of set 0 only.
	parts: DownloadParts,
}

/// Progress of every data set.
#[derive(Debug, Default)]
pub struct Downloads {
	sets: BTreeMap<u8, SetProgress>,
}

impl Downloads {
	/// Takes one download message.
	pub fn on_message(
		&mut self,
		download: &DataDownload,
	) -> DownloadUpdate {
		let set = self.sets.entry(download.data_set).or_insert_with(|| SetProgress {
			next_acknowledgement_at: BYTES_BETWEEN_PART_ACKS,
			..SetProgress::default()
		});
		if set.complete {
			return DownloadUpdate::default();
		}
		let mut update = DownloadUpdate::default();
		match &download.content {
			DownloadContent::Whole(data) => {
				set.received = data.len();
				set.total = Some(data.len());
				set.complete = true;
				if download.data_set == DATA_SET_CONNECTION_DETAILS {
					set.parts.add(&DownloadContent::Part {
						total: data.len() as i32,
						offset: 0,
						data: data.clone(),
					});
				}
			}
			DownloadContent::Part {
				total,
				data,
				..
			} => {
				let total = usize::try_from(*total).unwrap_or(0);
				set.total = Some(total);
				set.received += data.len();
				if download.data_set == DATA_SET_CONNECTION_DETAILS {
					set.parts.add(&download.content);
				}
				set.complete = set.received >= total;
				if !set.complete && set.received >= set.next_acknowledgement_at {
					set.next_acknowledgement_at += BYTES_BETWEEN_PART_ACKS;
					update.acknowledge = Some(download.data_set);
				}
			}
			DownloadContent::Other {
				..
			} => {}
		}
		if set.complete {
			update.completed = Some(download.data_set);
		}
		update
	}

	/// True when the set arrived in full.
	pub fn is_complete(
		&self,
		set: u8,
	) -> bool {
		self.sets.get(&set).is_some_and(|s| s.complete)
	}

	/// Bytes of a set received so far.
	pub fn received_bytes(
		&self,
		set: u8,
	) -> usize {
		self.sets.get(&set).map_or(0, |s| s.received)
	}

	/// The joined bytes of set 0 (the connection details), once it is complete.
	pub fn connection_details_bytes(&self) -> Option<Vec<u8>> {
		let set = self.sets.get(&DATA_SET_CONNECTION_DETAILS)?;
		set.complete.then(|| set.parts.assemble().bytes)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn part(
		set: u8,
		total: i32,
		offset: i32,
		len: usize,
	) -> DataDownload {
		DataDownload {
			data_set: set,
			content: DownloadContent::Part {
				total,
				offset,
				data: vec![7; len],
			},
		}
	}

	#[test]
	fn a_set_in_parts_completes_with_its_last_part() {
		let mut downloads = Downloads::default();
		assert_eq!(downloads.on_message(&part(1, 1500, 0, 1024)).completed, None);
		assert_eq!(downloads.on_message(&part(1, 1500, 1024, 476)).completed, Some(1));
		assert!(downloads.is_complete(1));
		assert_eq!(downloads.received_bytes(1), 1500);
	}

	#[test]
	fn a_small_set_arrives_whole() {
		let mut downloads = Downloads::default();
		let whole = DataDownload {
			data_set: 4,
			content: DownloadContent::Whole(vec![1, 2, 3]),
		};
		assert_eq!(downloads.on_message(&whole).completed, Some(4));
	}

	#[test]
	fn a_big_set_asks_for_a_part_acknowledgement_every_204800_bytes() {
		let mut downloads = Downloads::default();
		let total = 500_000;
		let mut acknowledgements = 0;
		let mut offset = 0;
		while offset < total {
			let len = 1024.min(total - offset);
			let update = downloads.on_message(&part(3, total as i32, offset as i32, len));
			acknowledgements += usize::from(update.acknowledge.is_some());
			offset += len;
		}
		assert_eq!(acknowledgements, 2);
		assert!(downloads.is_complete(3));
	}

	#[test]
	fn the_connection_details_bytes_are_joined_in_order() {
		let mut downloads = Downloads::default();
		downloads.on_message(&part(0, 4, 0, 3));
		downloads.on_message(&part(0, 4, 3, 1));
		assert_eq!(downloads.connection_details_bytes(), Some(vec![7; 4]));
	}
}
