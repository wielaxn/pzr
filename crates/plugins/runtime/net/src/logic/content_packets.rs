//! How the bytes of the content are cut into the packets the client expects: data set parts, chunk pieces, the clock sync.
//!
//! Pure functions, one rule each; the content builders call them.

use pz_protocol::Writer;
use pz_protocol::fields::Flag;
use pz_protocol::messages::chunks::{CHUNK_PIECE_BYTES, ChunkPiece};
use pz_protocol::messages::downloads::{DataDownload, DownloadContent};
use pz_protocol::messages::world::ClockSync;

use crate::types::clock::Millis;

/// Parts of a data set hold at most this many bytes, and a set under it is sent whole (spec L4.1, L4.2).
const DOWNLOAD_PART_BYTES: usize = 1024;
/// Time of day in hours when the stock server sent its first clock sync, 5.59 s after the connection (cap12, spec
/// packets-first-set P2.6: 9.2685).
const TIME_OF_DAY_AT_FIRST_SYNC_HOURS: f64 = 9.2685;
/// Seconds after the connection of that first sync.
const FIRST_SYNC_AFTER_SECONDS: f64 = 5.59;
/// Game hours that pass per real second: 9.3134 at 15.70 s against 9.2685 at 5.59 s (cap12, P2.6).
const GAME_HOURS_PER_REAL_SECOND: f64 = (9.3134 - 9.2685) / (15.70 - 5.59);
const HOURS_PER_DAY: f64 = 24.0;
const MILLIS_PER_SECOND: f64 = 1000.0;

/// The download messages that carry a data set.
pub fn download_messages(
	set: u8,
	bytes: &[u8],
) -> Vec<DataDownload> {
	if bytes.len() < DOWNLOAD_PART_BYTES {
		return vec![DataDownload {
			data_set: set,
			content: DownloadContent::Whole(bytes.to_vec()),
		}];
	}
	let total = i32::try_from(bytes.len()).unwrap_or(i32::MAX);
	bytes
		.chunks(DOWNLOAD_PART_BYTES)
		.enumerate()
		.map(|(index, part)| DataDownload {
			data_set: set,
			content: DownloadContent::Part {
				total,
				offset: i32::try_from(index * DOWNLOAD_PART_BYTES).unwrap_or(i32::MAX),
				data: part.to_vec(),
			},
		})
		.collect()
}

/// The pieces a chunk stream travels in, each of at most 1,000 bytes (spec packets-first-set P3.2).
pub fn chunk_pieces(
	request: i32,
	stream: &[u8],
) -> Vec<ChunkPiece> {
	let total_length = i32::try_from(stream.len()).unwrap_or(i32::MAX);
	let piece_count = i32::try_from(stream.len().div_ceil(CHUNK_PIECE_BYTES)).unwrap_or(i32::MAX);
	stream
		.chunks(CHUNK_PIECE_BYTES)
		.enumerate()
		.map(|(index, data)| ChunkPiece {
			request,
			piece_count,
			piece_index: i32::try_from(index).unwrap_or(i32::MAX),
			total_length,
			offset: i32::try_from(index * CHUNK_PIECE_BYTES).unwrap_or(i32::MAX),
			data: data.to_vec(),
		})
		.collect()
}

/// The body that tells the client which requested chunks it does not need: a count, then the request numbers (spec P3.1, source only).
pub fn not_required_body(numbers: &[i32]) -> Option<Vec<u8>> {
	let mut writer = Writer::new();
	writer.count_i32(numbers.len(), "chunks not required");
	for &number in numbers {
		writer.i32(number);
	}
	writer.finish().ok()
}

/// The clock sync for `now`: the time of day moves at the rate the stock server's did (cap12), from the moment the world clock started.
/// Nights survived stay 0.
pub fn clock_sync(
	now: Millis,
	world_started: Millis,
) -> ClockSync {
	let seconds = now.saturating_sub(world_started) as f64 / MILLIS_PER_SECOND;
	let hours = TIME_OF_DAY_AT_FIRST_SYNC_HOURS
		+ (seconds - FIRST_SYNC_AFTER_SECONDS) * GAME_HOURS_PER_REAL_SECOND;
	ClockSync {
		fast_forward: Flag::new(false),
		time_of_day: hours.rem_euclid(HOURS_PER_DAY) as f32,
		nights_survived: 0,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_set_of_133350_bytes_goes_out_in_131_parts_like_the_stock_server() {
		let parts = download_messages(0, &vec![0; 133_350]);
		assert_eq!(parts.len(), 131);
		let DownloadContent::Part {
			total,
			offset,
			data,
		} = &parts[130].content
		else {
			panic!("a part");
		};
		assert_eq!((*total, *offset, data.len()), (133_350, 133_120, 230));
	}

	#[test]
	fn a_set_under_1024_bytes_goes_out_whole() {
		let parts = download_messages(2, &[1, 2]);
		assert_eq!(parts.len(), 1);
		assert_eq!(parts[0].content, DownloadContent::Whole(vec![1, 2]));
	}

	#[test]
	fn a_stream_of_2500_bytes_travels_in_three_pieces() {
		let pieces = chunk_pieces(9, &[0; 2500]);
		assert_eq!(pieces.len(), 3);
		assert_eq!((pieces[2].piece_index, pieces[2].offset, pieces[2].data.len()), (2, 2000, 500));
	}

	#[test]
	fn the_clock_reads_9_2685_at_the_time_of_the_stock_servers_first_sync() {
		let sync = clock_sync(5_590, 0);
		assert!((f64::from(sync.time_of_day) - 9.2685).abs() < 1e-3);
	}

	#[test]
	fn the_clock_wraps_at_midnight() {
		let sync = clock_sync(4_000_000, 0);
		assert!(sync.time_of_day >= 0.0 && sync.time_of_day < 24.0);
	}
}
