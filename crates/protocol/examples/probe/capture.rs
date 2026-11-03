//! Reading a proxy capture: one JSON object per line in `datagrams.jsonl` (see `tools/protocol/capture.py`).

use std::path::Path;

use pz_protocol::Direction;
use serde_json::Value;

/// One captured UDP datagram.
pub struct CapturedDatagram {
    /// Capture sequence number.
    pub seq: u64,
    /// Seconds on the capture's monotonic clock.
    pub mono: f64,
    /// Which way it travelled.
    pub direction: Direction,
    /// The client endpoint, to keep connections apart.
    pub client: String,
    /// The UDP payload.
    pub bytes: Vec<u8>,
}

/// Loads `datagrams.jsonl` from a capture directory (or the file itself).
pub fn load_capture(path: &Path) -> Result<Vec<CapturedDatagram>, String> {
    let file = if path.is_dir() {
        path.join("datagrams.jsonl")
    } else {
        path.to_path_buf()
    };
    let text = std::fs::read_to_string(&file)
        .map_err(|e| format!("cannot read {}: {e}", file.display()))?;
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(n, line)| parse_row(line).map_err(|e| format!("{}:{}: {e}", file.display(), n + 1)))
        .collect()
}

fn parse_row(line: &str) -> Result<CapturedDatagram, String> {
    let row: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
    let text = |key: &str| row[key].as_str().ok_or_else(|| format!("missing {key}"));
    let direction = Direction::from_short_name(text("dir")?)
        .ok_or_else(|| "dir is not c2s or s2c".to_owned())?;
    Ok(CapturedDatagram {
        seq: row["seq"].as_u64().ok_or("missing seq")?,
        mono: row["mono"].as_f64().ok_or("missing mono")?,
        direction,
        client: row["client"].as_str().unwrap_or("").to_owned(),
        bytes: decode_hex(text("hex")?)?,
    })
}

fn decode_hex(text: &str) -> Result<Vec<u8>, String> {
    if !text.len().is_multiple_of(2) {
        return Err("odd hex length".to_owned());
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).map_err(|e| e.to_string()))
        .collect()
}
