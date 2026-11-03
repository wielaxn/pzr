//! Streams that span packets, on invented data (spec L4, P3).

mod common;

use std::io::Write;

use common::{hex, string_field};
use flate2::Compression;
use flate2::write::ZlibEncoder;
use pz_protocol::messages::chunks::{CHUNK_PIECE_BYTES, ChunkPiece};
use pz_protocol::messages::downloads::DownloadContent;
use pz_protocol::streams::chunk::{CHUNK_HEADER_BYTES, CHUNK_SAVE_VERSION};
use pz_protocol::streams::{
    ChunkDownload, ConnectionDetails, DownloadParts, inflate_zlib, verify_chunk_header,
};
use pz_protocol::{ProtocolError, Writer};

fn part(total: i32, offset: i32, data: &[u8]) -> DownloadContent {
    DownloadContent::Part {
        total,
        offset,
        data: data.to_vec(),
    }
}

// L4.1: parts arrive in any order, are joined by offset, and the total must match.
#[test]
fn download_parts_join_by_offset() {
    let mut parts = DownloadParts::new();
    parts.add(&part(5, 3, &[4, 5]));
    parts.add(&part(5, 0, &[1, 2, 3]));
    parts.add(&DownloadContent::Whole(vec![9, 9]));
    let assembled = parts.assemble();
    assert_eq!(assembled.bytes, [1, 2, 3, 4, 5]);
    assert!(assembled.is_complete());
}

#[test]
fn download_with_a_gap_or_wrong_total_is_not_complete() {
    let mut gap = DownloadParts::new();
    gap.add(&part(6, 0, &[1, 2]));
    gap.add(&part(6, 4, &[5, 6]));
    let assembled = gap.assemble();
    assert_eq!(assembled.gaps, 1);
    assert!(!assembled.is_complete());
    let mut short = DownloadParts::new();
    short.add(&part(9, 0, &[1, 2]));
    assert!(!short.assemble().is_complete());
}

// L4.7 to L4.11: the leading sections of the connection details, and how many bytes they use.
#[test]
fn connection_details_prefix() {
    let mut data = hex("00 00000020 00 00");
    data.extend(string_field("user"));
    data.extend(string_field("Have no capabilities."));
    data.extend(hex("3f666666 3f666666 3f666666 3f800000 000007d0 01 01 01"));
    data.extend(string_field("Muldraugh, KY"));
    data.extend(hex("00000001"));
    for text in ["mod", "123", "My Mod"] {
        data.extend(string_field(text));
    }
    data.extend(hex("00002a39 000024c4 00000000 00000001"));
    data.extend(string_field("Open"));
    data.extend(string_field("true"));
    let prefix_len = data.len();
    data.extend(hex("deadbeef"));
    let (details, used) = ConnectionDetails::read_prefix(&data).unwrap();
    assert_eq!(used, prefix_len);
    assert_eq!(
        (details.max_players, details.map.as_str(), details.start),
        (32, "Muldraugh, KY", [10809, 9412, 0])
    );
    assert_eq!(details.mods[0].display_name, "My Mod");
    let mut w = Writer::new();
    details.write(&mut w);
    assert_eq!(w.finish().unwrap(), &data[..used]);
}

fn compress(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(bytes).unwrap();
    encoder.finish().unwrap()
}

/// A chunk file: i32 0, version, inflated length, CRC-32 of the body in an i64, body.
fn chunk_file(body: &[u8]) -> Vec<u8> {
    let mut file = vec![0, 0, 0, 0, CHUNK_SAVE_VERSION];
    file.extend(((CHUNK_HEADER_BYTES + body.len()) as i32).to_be_bytes());
    file.extend(i64::from(crc32fast::hash(body)).to_be_bytes());
    file.extend_from_slice(body);
    file
}

fn pieces_of(request: i32, stream: &[u8]) -> Vec<ChunkPiece> {
    let count = stream.len().div_ceil(CHUNK_PIECE_BYTES) as i32;
    stream
        .chunks(CHUNK_PIECE_BYTES)
        .enumerate()
        .map(|(index, data)| ChunkPiece {
            request,
            piece_count: count,
            piece_index: index as i32,
            total_length: stream.len() as i32,
            offset: (index * CHUNK_PIECE_BYTES) as i32,
            data: data.to_vec(),
        })
        .collect()
}

// P3.2 to P3.6: pieces of 1,000 bytes make one zlib stream that inflates to a file with a checked header.
#[test]
fn chunk_pieces_join_inflate_and_pass_the_header_check() {
    let mut state = 12345u32;
    let body: Vec<u8> = (0..6_000)
        .map(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 24) as u8
        })
        .collect();
    let file = chunk_file(&body);
    let stream = compress(&file);
    assert!(stream.len() > CHUNK_PIECE_BYTES, "needs several pieces");
    let mut download = ChunkDownload::new();
    for piece in pieces_of(3, &stream).into_iter().rev() {
        download.add(piece);
    }
    let joined = download.compressed_stream().unwrap();
    assert_eq!(joined, stream);
    let inflated = inflate_zlib(&joined, 1 << 20).unwrap();
    assert_eq!(inflated.bytes, file);
    assert!(verify_chunk_header(&inflated.bytes));
}

#[test]
fn chunk_header_check_catches_each_field() {
    let file = chunk_file(&[1, 2, 3, 4]);
    assert!(verify_chunk_header(&file));
    let mut wrong_version = file.clone();
    wrong_version[4] = 250;
    let mut wrong_length = file.clone();
    wrong_length[8] += 1;
    let mut wrong_crc = file.clone();
    *wrong_crc.last_mut().unwrap() ^= 1;
    for bad in [
        wrong_version,
        wrong_length,
        wrong_crc,
        file[..10].to_vec(),
        Vec::new(),
    ] {
        assert!(!verify_chunk_header(&bad));
    }
}

#[test]
fn chunk_pieces_that_do_not_fit_are_refused() {
    let stream = compress(&chunk_file(&vec![5u8; 8000]));
    let pieces = pieces_of(1, &stream);
    let mut missing = ChunkDownload::new();
    for piece in pieces.iter().skip(1).cloned() {
        missing.add(piece);
    }
    assert!(missing.compressed_stream().is_err(), "piece 0 missing");
    let mut misplaced = ChunkDownload::new();
    for mut piece in pieces.iter().cloned() {
        piece.offset += 1;
        misplaced.add(piece);
    }
    assert!(misplaced.compressed_stream().is_err());
    assert!(ChunkDownload::new().compressed_stream().is_err());
}

#[test]
fn inflate_refuses_damaged_short_long_and_oversized_streams() {
    let stream = compress(&vec![1u8; 4000]);
    assert!(inflate_zlib(&stream, 1 << 20).is_ok());
    assert!(
        inflate_zlib(&stream[..stream.len() - 3], 1 << 20).is_err(),
        "cut short"
    );
    let mut trailing = stream.clone();
    trailing.push(0);
    assert_eq!(
        inflate_zlib(&trailing, 1 << 20),
        Err(ProtocolError::TrailingBytes { count: 1 })
    );
    let mut damaged = stream.clone();
    damaged[0] = 0;
    assert!(inflate_zlib(&damaged, 1 << 20).is_err());
    assert!(inflate_zlib(&stream, 100).is_err(), "past the output limit");
    assert!(inflate_zlib(&[], 100).is_err());
}
