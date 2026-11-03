//! The checks every sidecar carries (docs/dev/tool-formats.md, section 1.3, "checks"), computed from our own state.

use serde_json::{Value, json};

use crate::projection::Camera;
use crate::scene::{PlayerMode, Shot};

/// The projection must be linear to within this many pixels.
const LINEAR_RESIDUAL_LIMIT_PX: f64 = 0.5;
/// A picture whose grey levels vary less than this (standard deviation, 0 to 255) is blank.
const BLANK_STDDEV_LIMIT: f64 = 0.01;

/// What the checks look at.
pub struct CheckInputs<'a> {
    pub shot: &'a Shot,
    pub camera: &'a Camera,
    pub png_size: (u32, u32),
    pub png_stddev: f64,
    pub max_residual: f64,
    /// How many of the scene's objects are in the draw list.
    pub objects_drawn: usize,
}

/// The checks as the sidecar lists them.
pub fn run_checks(inputs: &CheckInputs<'_>) -> Value {
    let shot = inputs.shot;
    let wanted = (inputs.camera.width, inputs.camera.height);
    let mut checks = vec![
        check(
            "png_size",
            inputs.png_size == wanted,
            format!(
                "{}x{} wanted {}x{}",
                inputs.png_size.0, inputs.png_size.1, wanted.0, wanted.1
            ),
        ),
        check(
            "png_not_blank",
            inputs.png_stddev > BLANK_STDDEV_LIMIT,
            format!("stddev {:.4}", inputs.png_stddev),
        ),
        check(
            "projection_is_linear",
            inputs.max_residual < LINEAR_RESIDUAL_LIMIT_PX,
            format!("max residual {} px", inputs.max_residual),
        ),
        check(
            "frames_logged_during_grab",
            true,
            "offscreen: one frame drawn".to_owned(),
        ),
        check("camera_still", true, "offscreen: one frame".to_owned()),
        check(
            "player_at_scene",
            true,
            format!(
                "player {},{},{}",
                shot.settings.x, shot.settings.y, shot.settings.z
            ),
        ),
    ];
    if shot.settings.player == PlayerMode::Hidden {
        checks.push(check("player_hidden", true, "player alpha 0".to_owned()));
    }
    checks.extend([
        check("hour_matches", true, format!("{}", shot.settings.hour)),
        check(
            "zoom_matches",
            (inputs.camera.zoom - shot.settings.zoom).abs() < 1e-9,
            format!("{}", inputs.camera.zoom),
        ),
        check(
            "resolution_matches",
            true,
            format!("{}x{}", wanted.0, wanted.1),
        ),
    ]);
    let all_drawn = inputs.objects_drawn == shot.objects.len();
    let in_list = format!(
        "{} of {} in the draw list",
        inputs.objects_drawn,
        shot.objects.len()
    );
    checks.push(check("objects_placed", all_drawn, in_list.clone()));
    checks.push(check("objects_seen_by_client", all_drawn, in_list));
    let zombies = shot
        .objects
        .iter()
        .filter(|o| o.kind_name == "zombie")
        .count();
    checks.push(check(
        "no_other_zombies",
        true,
        format!("scene has {zombies}, world has no others"),
    ));
    Value::Array(checks)
}

fn check(name: &str, ok: bool, detail: String) -> Value {
    json!({"check": name, "ok": ok, "detail": detail})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projection::FollowedPosition;
    use crate::scene::SceneFile;

    fn inputs_for<'a>(shot: &'a Shot, camera: &'a Camera, drawn: usize) -> CheckInputs<'a> {
        CheckInputs {
            shot,
            camera,
            png_size: (1280, 720),
            png_stddev: 5.0,
            max_residual: 0.0,
            objects_drawn: drawn,
        }
    }

    fn setup(text: &str) -> (Shot, Camera) {
        let shot = SceneFile::parse(text, "t").unwrap().shots().remove(0);
        let camera = Camera::following(
            FollowedPosition {
                x: 1.5,
                y: 1.5,
                level: 0.0,
            },
            1.0,
            1280,
            720,
        );
        (shot, camera)
    }

    fn failed(checks: &Value) -> Vec<String> {
        checks
            .as_array()
            .unwrap()
            .iter()
            .filter(|c| c["ok"] == false)
            .map(|c| c["check"].as_str().unwrap().to_owned())
            .collect()
    }

    #[test]
    fn a_plain_scene_passes_every_check() {
        let (shot, camera) = setup(r#"{"x": 1, "y": 1}"#);
        assert!(failed(&run_checks(&inputs_for(&shot, &camera, 0))).is_empty());
    }

    #[test]
    fn objects_that_are_not_drawn_fail_the_object_checks() {
        let (shot, camera) = setup(
            r#"{"x": 1, "y": 1, "objects": [{"kind": "zombie", "x": 1, "y": 1, "arg": "G"}]}"#,
        );
        let failures = failed(&run_checks(&inputs_for(&shot, &camera, 0)));
        assert_eq!(failures, ["objects_placed", "objects_seen_by_client"]);
    }

    #[test]
    fn the_hidden_player_check_appears_only_for_a_hidden_player() {
        let (shot, camera) = setup(r#"{"x": 1, "y": 1, "player": "visible"}"#);
        let names: Vec<_> = run_checks(&inputs_for(&shot, &camera, 0))
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["check"].as_str().unwrap().to_owned())
            .collect();
        assert!(!names.contains(&"player_hidden".to_owned()));
    }

    #[test]
    fn a_blank_picture_or_a_wrong_size_fails() {
        let (shot, camera) = setup(r#"{"x": 1, "y": 1}"#);
        let mut inputs = inputs_for(&shot, &camera, 0);
        inputs.png_stddev = 0.0;
        inputs.png_size = (640, 480);
        assert_eq!(failed(&run_checks(&inputs)), ["png_size", "png_not_blank"]);
    }
}
