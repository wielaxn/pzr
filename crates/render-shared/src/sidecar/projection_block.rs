//! The `projection` block: the probed squares and the linear fit of their screen positions.

use serde_json::{Value, json};

use crate::projection::{Camera, world_to_screen_units};
use crate::scene::Shot;

/// The squares probed around the player: dx and dy run from minus this to plus this.
const GRID_RADIUS: i32 = 4;
/// Pixel positions are written with this many decimals.
const PIXEL_DECIMALS: i32 = 2;
/// A fit of exact positions: the per-square steps are the projection's own.
const STEP_X_PER_X: f64 = 64.0;
const STEP_X_PER_Y: f64 = -64.0;
const STEP_Y_PER_X: f64 = 32.0;
const STEP_Y_PER_Y: f64 = 32.0;

/// One probed square: where its north corner is on screen.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectionPoint {
    pub label: String,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub iso: (i64, i64),
    pub exact: (f64, f64),
    pub pixel: (f64, f64),
}

impl ProjectionPoint {
    fn at(label: String, (x, y, z): (i32, i32, i32), camera: &Camera) -> ProjectionPoint {
        let (iso_x, iso_y) = world_to_screen_units(f64::from(x), f64::from(y), f64::from(z));
        let exact = camera.exact_position(f64::from(x), f64::from(y), f64::from(z));
        let (pixel_x, pixel_y) = camera.exact_to_pixels(exact);
        ProjectionPoint {
            label,
            x,
            y,
            z,
            iso: (iso_x as i64, iso_y as i64),
            exact,
            pixel: (
                round_to(pixel_x, PIXEL_DECIMALS),
                round_to(pixel_y, PIXEL_DECIMALS),
            ),
        }
    }

    /// `[label, x, y, z, iso_x, iso_y, exact_x, exact_y, pixel_x, pixel_y]`.
    pub fn to_json(&self) -> Value {
        json!([
            self.label,
            self.x,
            self.y,
            self.z,
            self.iso.0,
            self.iso.1,
            self.exact.0,
            self.exact.1,
            self.pixel.0,
            self.pixel.1
        ])
    }
}

fn round_to(value: f64, decimals: i32) -> f64 {
    let scale = 10f64.powi(decimals);
    (value * scale).round() / scale
}

/// The probed squares in the order the stock side writes them: the 9 by 9 grid around the player (`dx` outer),
/// then every object, then the scene's probes.
pub fn projection_points(shot: &Shot, camera: &Camera) -> Vec<ProjectionPoint> {
    let s = &shot.settings;
    let mut points = Vec::new();
    for dx in -GRID_RADIUS..=GRID_RADIUS {
        for dy in -GRID_RADIUS..=GRID_RADIUS {
            let label = format!("grid:{dx},{dy}");
            points.push(ProjectionPoint::at(
                label,
                (s.x + dx, s.y + dy, s.z),
                camera,
            ));
        }
    }
    for (index, object) in shot.objects.iter().enumerate() {
        let label = format!("obj{}:{}", index + 1, object.kind_name);
        points.push(ProjectionPoint::at(
            label,
            (object.x, object.y, object.z),
            camera,
        ));
    }
    for probe in &shot.probes {
        points.push(ProjectionPoint::at(
            probe.label.clone(),
            (probe.x, probe.y, probe.z),
            camera,
        ));
    }
    points
}

/// The linear fit `exact = step_x * x + step_y * y + offset` of the probed squares.
#[derive(Debug, Clone, PartialEq)]
pub struct Fit {
    pub x_offset: f64,
    pub y_offset: f64,
    pub max_residual: f64,
}

impl Fit {
    pub fn to_json(&self) -> Value {
        json!({
            "x": {"per_square_x": STEP_X_PER_X, "per_square_y": STEP_X_PER_Y, "offset": self.x_offset},
            "y": {"per_square_x": STEP_Y_PER_X, "per_square_y": STEP_Y_PER_Y, "offset": self.y_offset},
            "max_residual_px": self.max_residual,
        })
    }
}

/// Fits the points with the projection's own per-square steps; the offset is the first point's.
pub fn fit_of(points: &[ProjectionPoint]) -> Fit {
    let Some(first) = points.first() else {
        return Fit {
            x_offset: 0.0,
            y_offset: 0.0,
            max_residual: 0.0,
        };
    };
    let residual_x = |p: &ProjectionPoint| {
        p.exact.0 - STEP_X_PER_X * f64::from(p.x) - STEP_X_PER_Y * f64::from(p.y)
    };
    let residual_y = |p: &ProjectionPoint| {
        p.exact.1 - STEP_Y_PER_X * f64::from(p.x) - STEP_Y_PER_Y * f64::from(p.y)
    };
    let (x_offset, y_offset) = (residual_x(first), residual_y(first));
    let max_residual = points
        .iter()
        .map(|p| {
            (residual_x(p) - x_offset)
                .abs()
                .max((residual_y(p) - y_offset).abs())
        })
        .fold(0.0, f64::max);
    Fit {
        x_offset,
        y_offset,
        max_residual,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projection::FollowedPosition;
    use crate::scene::SceneFile;

    fn shot_of(text: &str) -> (Shot, Camera) {
        let shot = SceneFile::parse(text, "t").unwrap().shots().remove(0);
        let (px, py) = shot.settings.player_position();
        let at = FollowedPosition {
            x: px,
            y: py,
            level: f64::from(shot.settings.z),
        };
        let camera = Camera::following(at, shot.settings.zoom, 1280, 720);
        (shot, camera)
    }

    #[test]
    fn the_grid_comes_first_then_objects_then_probes() {
        let text = r#"{"x": 10, "y": 20, "objects": [{"kind": "zombie", "x": 12, "y": 20, "arg": "G"}],
                       "probes": [{"label": "door", "x": 11, "y": 21}]}"#;
        let (shot, camera) = shot_of(text);
        let points = projection_points(&shot, &camera);
        assert_eq!(points.len(), 81 + 1 + 1);
        assert_eq!(points[0].label, "grid:-4,-4");
        assert_eq!(points[1].label, "grid:-4,-3");
        assert_eq!(points[80].label, "grid:4,4");
        assert_eq!(points[81].label, "obj1:zombie");
        assert_eq!(points[82].label, "door");
    }

    #[test]
    fn the_player_square_corner_is_half_a_tile_up_and_left_of_the_feet() {
        let (shot, camera) = shot_of(r#"{"x": 10, "y": 20}"#);
        let points = projection_points(&shot, &camera);
        let middle = points.iter().find(|p| p.label == "grid:0,0").unwrap();
        assert_eq!(middle.exact, (640.0, 384.0));
        assert_eq!(middle.pixel, (640.0, 384.0));
    }

    #[test]
    fn squares_on_one_level_fit_with_no_residual() {
        let (shot, camera) = shot_of(r#"{"x": 10, "y": 20, "z": 1}"#);
        let fit = fit_of(&projection_points(&shot, &camera));
        assert_eq!(fit.max_residual, 0.0);
    }

    #[test]
    fn squares_on_two_levels_do_not_fit_one_line() {
        let text = r#"{"x": 10, "y": 20, "probes": [{"label": "up", "x": 10, "y": 20, "z": 1}]}"#;
        let (shot, camera) = shot_of(text);
        assert_eq!(
            fit_of(&projection_points(&shot, &camera)).max_residual,
            192.0
        );
    }

    #[test]
    fn pixels_are_the_exact_position_over_the_zoom_rounded_to_two_decimals() {
        let text = r#"{"x": 10, "y": 20, "phases": [{"name": "z", "zoom": 0.75}]}"#;
        let (shot, camera) = shot_of(text);
        let point = projection_points(&shot, &camera)
            .into_iter()
            .find(|p| p.label == "grid:1,0")
            .unwrap();
        assert_eq!(point.exact.0, 544.0);
        assert_eq!(point.pixel.0, 725.33);
    }
}
