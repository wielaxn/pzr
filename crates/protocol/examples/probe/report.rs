//! Printing the analysis and writing the JSON the harness compares.

use serde_json::{Map, Value, json};

use crate::analysis::{Analysis, Coverage, PacketKey};
use crate::stream_checks::check_streams;

fn key_name((direction, type_id): &PacketKey) -> String {
    format!("{}:{}", direction.short_name(), type_id)
}

fn channel_json(channel: &Option<u8>) -> Value {
    channel.map_or(Value::Null, |c| json!(c))
}

fn coverage_json(c: &Coverage) -> Value {
    json!({
        "packets": c.packets,
        "body_bytes": c.body_bytes,
        "decoded_bytes": c.decoded_bytes,
        "full": c.full,
        "partial": c.partial,
        "error": c.failed,
        "none": c.no_codec,
        "mismatch": c.mismatch,
        "reliability": c.reliability,
        "channel": c.channels.iter().map(channel_json).collect::<Vec<_>>(),
        "first_s": c.first_seconds,
        "min": c.smallest_body,
        "max": c.largest_body,
    })
}

fn build_internal(analysis: &Analysis) -> Value {
    let counts: Map<String, Value> = analysis
        .connection_messages
        .iter()
        .map(|((direction, id), count)| {
            (
                format!("{} {:#04x}", direction.short_name(), id),
                json!(count),
            )
        })
        .collect();
    Value::Object(counts)
}

fn channel_names(channels: &std::collections::BTreeSet<Option<u8>>) -> String {
    let names: Vec<String> = channels
        .iter()
        .map(|c| c.map_or("-".to_owned(), |c| c.to_string()))
        .collect();
    names.join(",")
}

/// The report in the shape of `tools/protocol/roundtrip.py --json`.
pub fn build(analysis: &Analysis) -> Value {
    let coverage: Map<String, Value> = analysis
        .coverage
        .iter()
        .map(|(key, c)| (key_name(key), coverage_json(c)))
        .collect();
    let internal = build_internal(analysis);
    json!({
        "datagram_mismatches": analysis.datagram_mismatches.iter().map(|(seq, why)| json!([seq, why])).collect::<Vec<_>>(),
        "internal": internal,
        "internal_mismatches": analysis.connection_mismatches.iter().map(|(seq, why)| json!([seq, why])).collect::<Vec<_>>(),
        "coverage": coverage,
        "errors": analysis.errors.iter().map(|(seq, key, why)| json!([seq, key_name(key), why])).collect::<Vec<_>>(),
        "streams": check_streams(analysis),
    })
}

/// Prints the per-type table and totals like the Python tool.
pub fn print_report(analysis: &Analysis, streams: &Value) {
    println!(
        "datagram mismatches: {}   connection-message mismatches: {}",
        analysis.datagram_mismatches.len(),
        analysis.connection_mismatches.len()
    );
    println!("connection messages: {}", build_internal(analysis));
    println!();
    println!(
        "{:4} {:>4} {:>8} {:>5} {:>8} {:>8} {:>5} {:>5} {:>4} {:>5} {:>4}  rel/chan",
        "dir", "id", "first_s", "pkts", "bytes", "decoded", "full", "part", "err", "none", "mism"
    );
    let mut ordered: Vec<_> = analysis.coverage.iter().collect();
    ordered.sort_by(|a, b| a.1.first_seconds.total_cmp(&b.1.first_seconds));
    for ((direction, type_id), c) in &ordered {
        println!(
            "{:4} {:>4} {:>8} {:>5} {:>8} {:>8} {:>5} {:>5} {:>4} {:>5} {:>4}  {:?}/[{}]",
            direction.short_name(),
            type_id,
            c.first_seconds,
            c.packets,
            c.body_bytes,
            c.decoded_bytes,
            c.full,
            c.partial,
            c.failed,
            c.no_codec,
            c.mismatch,
            c.reliability,
            channel_names(&c.channels)
        );
    }
    print_totals(analysis);
    println!(
        "{}",
        serde_json::to_string_pretty(streams).unwrap_or_default()
    );
    for (seq, key, why) in analysis.errors.iter().take(20) {
        println!("error: datagram {seq} {} {why}", key_name(key));
    }
}

fn print_totals(analysis: &Analysis) {
    let packets: usize = analysis.coverage.iter().map(|(_, c)| c.packets).sum();
    let bytes: usize = analysis.coverage.iter().map(|(_, c)| c.body_bytes).sum();
    let decoded: usize = analysis.coverage.iter().map(|(_, c)| c.decoded_bytes).sum();
    let full: usize = analysis.coverage.iter().map(|(_, c)| c.full).sum();
    let partial: usize = analysis.coverage.iter().map(|(_, c)| c.partial).sum();
    let envelope_only: usize = analysis
        .coverage
        .iter()
        .map(|(_, c)| c.no_codec + c.failed)
        .sum();
    let typed = analysis
        .coverage
        .iter()
        .filter(|(_, c)| c.full + c.partial > 0)
        .count();
    println!();
    println!(
        "game packets {packets}; fully decoded {full} ({:.1}%); prefix {partial}; envelope only {envelope_only}; \
         body bytes {bytes}; decoded bytes {decoded} ({:.1}%)",
        percent(full, packets),
        percent(decoded, bytes)
    );
    println!(
        "(direction, type) pairs seen {}; with a codec that decoded something {typed}",
        analysis.coverage.len()
    );
}

fn percent(part: usize, whole: usize) -> f64 {
    if whole == 0 {
        0.0
    } else {
        100.0 * part as f64 / whole as f64
    }
}
