//! The round-trip analysis of a capture: the same checks as `tools/protocol/roundtrip.py`.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use pz_protocol::game::envelope::is_game_packet;
use pz_protocol::messages::chunks::ChunkRequestList;
use pz_protocol::messages::downloads::DownloadContent;
use pz_protocol::streams::{ChunkDownload, DownloadParts};
use pz_protocol::{
    ConnectionMessage, Datagram, DecodeStatus, Direction, Message, Packet, Reassembler,
    split_envelope,
};

use crate::capture::CapturedDatagram;

/// A (direction, type id) pair.
pub type PacketKey = (Direction, u16);

/// Per-type counts, as in the Python report.
#[derive(Default)]
pub struct Coverage {
    pub packets: usize,
    pub body_bytes: usize,
    pub decoded_bytes: usize,
    pub full: usize,
    pub partial: usize,
    pub failed: usize,
    pub no_codec: usize,
    pub mismatch: usize,
    pub reliability: BTreeSet<u8>,
    pub channels: BTreeSet<Option<u8>>,
    pub first_seconds: f64,
    pub smallest_body: usize,
    pub largest_body: usize,
}

/// Everything the checks found.
#[derive(Default)]
pub struct Analysis {
    pub datagram_mismatches: Vec<(u64, String)>,
    pub connection_messages: BTreeMap<(Direction, u8), usize>,
    pub connection_mismatches: Vec<(u64, String)>,
    pub coverage: Vec<(PacketKey, Coverage)>,
    pub errors: Vec<(u64, PacketKey, String)>,
    pub downloads: BTreeMap<u8, DownloadParts>,
    pub chunk_requests: BTreeMap<i32, (i32, i32, i64)>,
    pub chunk_downloads: BTreeMap<i32, ChunkDownload>,
}

impl Analysis {
    /// Packets whose decoded form did not re-encode to the original bytes, plus the datagram and connection
    /// message mismatches. Zero means the round trip is exact.
    pub fn mismatch_total(&self) -> usize {
        let packets: usize = self.coverage.iter().map(|(_, c)| c.mismatch).sum();
        self.datagram_mismatches.len() + self.connection_mismatches.len() + packets
    }

    fn coverage_for(&mut self, key: PacketKey, first_seconds: f64) -> &mut Coverage {
        let position = self.coverage.iter().position(|(k, _)| *k == key);
        let position = position.unwrap_or_else(|| {
            let fresh = Coverage {
                first_seconds,
                smallest_body: usize::MAX,
                ..Coverage::default()
            };
            self.coverage.push((key, fresh));
            self.coverage.len() - 1
        });
        &mut self.coverage[position].1
    }
}

/// Runs every check over the datagrams in capture order.
pub fn analyze(rows: &[CapturedDatagram]) -> Analysis {
    let mut analysis = Analysis::default();
    let mut reassemblers: HashMap<(Direction, String), Reassembler> = HashMap::new();
    let start = rows.first().map_or(0.0, |row| row.mono);
    for row in rows {
        check_datagram_round_trip(&mut analysis, row);
        let Ok(Datagram::Data(data)) = Datagram::decode(&row.bytes) else {
            continue;
        };
        let reassembler = reassemblers
            .entry((row.direction, row.client.clone()))
            .or_default();
        for frame in &data.frames {
            let whole = match reassembler.push(frame) {
                Ok(Some(whole)) => whole,
                Ok(None) => continue,
                Err(error) => {
                    analysis
                        .connection_mismatches
                        .push((row.seq, error.to_string()));
                    continue;
                }
            };
            let seconds = round_to_milliseconds(row.mono - start);
            let channel = frame.ordering.map(|o| o.channel);
            if is_game_packet(&whole) {
                record_game_packet(
                    &mut analysis,
                    row,
                    &whole,
                    frame.reliability as u8,
                    channel,
                    seconds,
                );
            } else {
                record_connection_message(&mut analysis, row, &whole);
            }
        }
    }
    analysis
}

/// Rounds like Python's `round(x, 3)`: the nearest value to the exact binary number, ties to even.
fn round_to_milliseconds(seconds: f64) -> f64 {
    format!("{seconds:.3}").parse().unwrap_or(seconds)
}

fn check_datagram_round_trip(analysis: &mut Analysis, row: &CapturedDatagram) {
    match Datagram::decode(&row.bytes).and_then(|datagram| datagram.encode()) {
        Ok(bytes) if bytes == row.bytes => {}
        Ok(_) => analysis
            .datagram_mismatches
            .push((row.seq, "re-encode differs".to_owned())),
        Err(error) => analysis
            .datagram_mismatches
            .push((row.seq, error.to_string())),
    }
}

fn record_connection_message(analysis: &mut Analysis, row: &CapturedDatagram, whole: &[u8]) {
    match ConnectionMessage::decode(whole).and_then(|message| message.encode()) {
        Ok(bytes) if bytes == whole => {
            *analysis
                .connection_messages
                .entry((row.direction, whole[0]))
                .or_default() += 1;
        }
        Ok(_) => analysis
            .connection_mismatches
            .push((row.seq, "re-encode differs".to_owned())),
        Err(error) => analysis
            .connection_mismatches
            .push((row.seq, error.to_string())),
    }
}

fn record_game_packet(
    analysis: &mut Analysis,
    row: &CapturedDatagram,
    whole: &[u8],
    reliability: u8,
    channel: Option<u8>,
    seconds: f64,
) {
    let Ok(envelope) = split_envelope(whole) else {
        analysis
            .errors
            .push((row.seq, (row.direction, 0), "bad envelope".to_owned()));
        return;
    };
    let key = (row.direction, envelope.type_id);
    let packet = Packet::decode(row.direction, envelope.type_id, envelope.body);
    let reencoded = packet.encode_body();
    let exact = reencoded.as_deref().ok() == Some(envelope.body);
    let coverage = analysis.coverage_for(key, seconds);
    coverage.packets += 1;
    coverage.body_bytes += envelope.body.len();
    coverage.smallest_body = coverage.smallest_body.min(envelope.body.len());
    coverage.largest_body = coverage.largest_body.max(envelope.body.len());
    coverage.reliability.insert(reliability);
    coverage.channels.insert(channel);
    match packet.status() {
        DecodeStatus::Full => coverage.full += 1,
        DecodeStatus::Partial => coverage.partial += 1,
        DecodeStatus::NoCodec => coverage.no_codec += 1,
        DecodeStatus::Failed => coverage.failed += 1,
    }
    if matches!(packet, Packet::Decoded { .. }) {
        if exact {
            coverage.decoded_bytes +=
                envelope.body.len() - packet.undecoded_bytes(envelope.body.len());
        } else {
            coverage.mismatch += 1;
            analysis
                .errors
                .push((row.seq, key, "re-encode differs".to_owned()));
        }
    }
    if let Packet::Failed { error, .. } = &packet {
        analysis.errors.push((row.seq, key, error.to_string()));
    }
    collect_stream_data(analysis, key, packet);
}

/// Keeps the messages the stream checks need: download parts, chunk requests and chunk pieces.
fn collect_stream_data(analysis: &mut Analysis, key: PacketKey, packet: Packet) {
    let status = packet.status();
    let Packet::Decoded { message, .. } = packet else {
        return;
    };
    match (key, message) {
        ((Direction::ServerToClient, _), Message::DataDownload(download)) => {
            if matches!(download.content, DownloadContent::Part { .. }) {
                analysis
                    .downloads
                    .entry(download.data_set)
                    .or_default()
                    .add(&download.content);
            }
        }
        ((Direction::ClientToServer, _), Message::ChunkRequestList(list))
            if status == DecodeStatus::Full =>
        {
            remember_chunk_requests(analysis, list);
        }
        ((Direction::ServerToClient, _), Message::ChunkPiece(piece))
            if status == DecodeStatus::Full =>
        {
            analysis
                .chunk_downloads
                .entry(piece.request)
                .or_default()
                .add(piece);
        }
        _ => {}
    }
}

fn remember_chunk_requests(analysis: &mut Analysis, list: ChunkRequestList) {
    for request in list.requests {
        analysis.chunk_requests.insert(
            request.number,
            (request.chunk_x, request.chunk_y, request.known_crc),
        );
    }
}
