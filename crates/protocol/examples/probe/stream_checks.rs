//! The stream checks of the Python tool: the connection-details download and the map chunk downloads.

use serde_json::{Map, Value, json};

use pz_protocol::Writer;
use pz_protocol::messages::downloads::DATA_SET_CONNECTION_DETAILS;
use pz_protocol::streams::{ConnectionDetails, inflate_zlib, verify_chunk_header};

use crate::analysis::Analysis;

/// Safety bound on one inflated chunk. The capture's largest is 11,725 bytes (spec P3.2); this is far above that and
/// only stops a damaged stream from growing without limit.
const MAX_INFLATED_CHUNK_BYTES: usize = 16 * 1024 * 1024;

/// The `streams` object of the report.
pub fn check_streams(analysis: &Analysis) -> Value {
    let mut downloads = Map::new();
    for (data_set, parts) in &analysis.downloads {
        let assembled = parts.assemble();
        let mut info = json!({
            "announced": assembled.announced,
            "received": assembled.bytes.len(),
            "gaps": assembled.gaps,
            "complete": assembled.is_complete(),
        });
        if *data_set == DATA_SET_CONNECTION_DETAILS && assembled.is_complete() {
            merge(&mut info, connection_details_summary(&assembled.bytes));
        }
        downloads.insert(data_set.to_string(), info);
    }
    json!({ "downloads": downloads, "chunks": check_chunks(analysis) })
}

fn merge(target: &mut Value, extra: Value) {
    if let (Some(target), Value::Object(extra)) = (target.as_object_mut(), extra) {
        target.extend(extra);
    }
}

fn connection_details_summary(data: &[u8]) -> Value {
    let (details, used) = match ConnectionDetails::read_prefix(data) {
        Ok(decoded) => decoded,
        Err(error) => return json!({ "error": error.to_string() }),
    };
    let mut writer = Writer::new();
    details.write(&mut writer);
    let re_encoded = writer.finish().ok();
    json!({
        "decoded_prefix_bytes": used,
        "re_encode_equal": re_encoded.as_deref() == Some(&data[..used]),
        "map": details.map,
        "max_players": details.max_players,
        "option_count": details.options.0.len(),
        "mod_count": details.mods.len(),
        "start": details.start,
        "role": details.role.name,
    })
}

fn check_chunks(analysis: &Analysis) -> Value {
    let mut complete = 0;
    let mut inflate_ok = 0;
    let mut header_ok = 0;
    let mut bad = Vec::new();
    let mut sizes = Vec::new();
    for (request, download) in &analysis.chunk_downloads {
        let Ok(stream) = download.compressed_stream() else {
            bad.push(*request);
            continue;
        };
        complete += 1;
        let Ok(inflated) = inflate_zlib(&stream, MAX_INFLATED_CHUNK_BYTES) else {
            bad.push(*request);
            continue;
        };
        inflate_ok += 1;
        sizes.push((stream.len(), inflated.bytes.len()));
        header_ok += usize::from(verify_chunk_header(&inflated.bytes));
    }
    let mut chunks = json!({
        "requested": analysis.chunk_requests.len(),
        "received": analysis.chunk_downloads.len(),
        "complete": complete,
        "inflate_ok": inflate_ok,
        "bad": bad,
    });
    if header_ok > 0 {
        chunks["header_ok"] = json!(header_ok);
    }
    if let (Some(smallest), Some(largest)) = (
        sizes.iter().map(|s| s.1).min(),
        sizes.iter().map(|s| s.1).max(),
    ) {
        chunks["compressed_total"] = json!(sizes.iter().map(|s| s.0).sum::<usize>());
        chunks["inflated_total"] = json!(sizes.iter().map(|s| s.1).sum::<usize>());
        chunks["inflated_min_max"] = json!([smallest, largest]);
    }
    chunks
}
