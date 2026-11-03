//! The render sidecar `<stem>.json` that sits next to `<stem>.png` (docs/dev/tool-formats.md, section 1.3): the
//! resolved scene, the projection numbers, the checks, and what the renderer did not honour.

mod checks;
mod climate;
mod projection_block;
mod squares;

use serde_json::{Value, json};

use crate::projection::Camera;
use crate::scene::{PlayerMode, Shot};

pub use checks::{CheckInputs, run_checks};
pub use climate::ClimateNumbers;
pub use projection_block::{ProjectionPoint, fit_of, projection_points};
pub use squares::{SQUARES_FORMAT, squares_json};

/// The format tag of a sidecar written by us.
pub const SIDECAR_FORMAT: &str = "pzr-scene-sidecar/1";
/// The producer name we write.
pub const PRODUCER: &str = "pzr";
/// The date the stock game's calendar starts on in the scenes (golden sidecars, `game_time`).
const SCENE_START_MONTH: i64 = 7;
const SCENE_START_DAY: i64 = 9;
/// The player's alpha when drawn and when hidden.
const PLAYER_VISIBLE_ALPHA: f64 = 1.0;
const PLAYER_HIDDEN_ALPHA: f64 = 0.0;

/// Who ran this: written to every sidecar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunInfo {
    pub run_id: String,
    /// The pinned jar's hash from `research-lock.json`.
    pub jar_sha256: String,
}

/// Everything the sidecar of one shot is made from.
pub struct SidecarParts<'a> {
    pub shot: &'a Shot,
    pub camera: &'a Camera,
    pub run: &'a RunInfo,
    pub png_name: &'a str,
    pub png_sha256: &'a str,
    pub png_width: u32,
    pub png_height: u32,
    /// Standard deviation of the picture's grey levels (0 to 255), for the blank-picture check.
    pub png_stddev: f64,
    /// Scene features the renderer did not honour.
    pub unsupported: Vec<String>,
    /// How many of the scene's objects are in the draw list.
    pub objects_drawn: usize,
    pub visibility: Option<Value>,
    pub grab_ms: (i64, i64),
}

/// The sidecar of one shot.
pub fn sidecar_json(parts: &SidecarParts<'_>) -> Value {
    let shot = parts.shot;
    let resolution = format!("{}x{}", parts.camera.width, parts.camera.height);
    let climate = ClimateNumbers::for_shot(shot);
    let points = projection_points(shot, parts.camera);
    let fit = fit_of(&points);
    let checks = run_checks(&CheckInputs {
        shot,
        camera: parts.camera,
        png_size: (parts.png_width, parts.png_height),
        png_stddev: parts.png_stddev,
        max_residual: fit.max_residual,
        objects_drawn: parts.objects_drawn,
    });
    let zombies = shot
        .objects
        .iter()
        .filter(|o| o.kind_name == "zombie")
        .count();
    json!({
        "format": SIDECAR_FORMAT,
        "producer": PRODUCER,
        "scene": shot.resolved_scene(&resolution),
        "phase": phase_json(shot),
        "visibility": parts.visibility.clone().unwrap_or(Value::Null),
        "resolution": resolution,
        "screenshot": parts.png_name,
        "screenshot_sha256": parts.png_sha256,
        "game_time": {"hour": shot.settings.hour, "start_month": SCENE_START_MONTH, "start_day": SCENE_START_DAY},
        "zoom": shot.settings.zoom,
        "zombies_in_world": zombies,
        "strays_removed": Value::Null,
        "grab_ms": [parts.grab_ms.0, parts.grab_ms.1],
        "projection": projection_json(parts, &points, &fit, &climate),
        "server_report": Value::Null,
        "checks": checks,
        "run_id": parts.run.run_id,
        "jar_sha256": parts.run.jar_sha256,
        "unsupported": parts.unsupported,
    })
}

fn phase_json(shot: &Shot) -> Value {
    match &shot.phase {
        None => Value::Null,
        Some(p) => json!({
            "phase": p.number, "phase_name": p.name, "phase_count": p.count, "phase_tiles": p.tile_count,
        }),
    }
}

fn projection_json(
    parts: &SidecarParts<'_>,
    points: &[ProjectionPoint],
    fit: &projection_block::Fit,
    climate: &ClimateNumbers,
) -> Value {
    json!({
        "frames_in_window": 1,
        "stable": true,
        "camera": camera_json(parts, climate),
        "points": points.iter().map(ProjectionPoint::to_json).collect::<Vec<_>>(),
        "fit": fit.to_json(),
        "point_fields": [
            "label", "x", "y", "z", "iso_x", "iso_y", "exact_x", "exact_y", "pixel_x", "pixel_y",
        ],
        "pixel_note": "pixel = exact / zoom: the north corner of the square's floor diamond in screenshot pixels; \
    the square's centre is 32 / zoom pixels lower",
    })
}

fn camera_json(parts: &SidecarParts<'_>, climate: &ClimateNumbers) -> Value {
    let (shot, camera) = (parts.shot, parts.camera);
    let (px, py) = shot.settings.player_position();
    let alpha = match shot.settings.player {
        PlayerMode::Visible => PLAYER_VISIBLE_ALPHA,
        PlayerMode::Hidden => PLAYER_HIDDEN_ALPHA,
    };
    json!({
        "offX": camera.offset_x, "offY": camera.offset_y, "zoom": camera.zoom,
        "screenW": camera.width, "screenH": camera.height,
        "left": 0, "top": 0, "width": camera.width, "height": camera.height,
        "hour": shot.settings.hour,
        "px": px, "py": py, "pz": shot.settings.z,
        "playerAlpha": alpha,
        "daylight": climate.daylight, "night": climate.night, "globalLight": climate.global_light,
        "fog": climate.fog, "cloud": climate.cloud, "precipitation": climate.precipitation, "wind": climate.wind,
    })
}
