//! Where along a vehicle a character can crawl in (spec vehicles.md V10). All arithmetic is 32-bit, one
//! operation at a time as written.

use super::geometry::Wheel;
use super::script::VehicleScript;

/// V10: wheels whose id contains this text (case-sensitive) are the left side.
const LEFT_SIDE_TEXT: &str = "Left";
/// V10: how many positions are tried on each side of a left wheel.
const POSITIONS_PER_WHEEL: u8 = 10;
/// V10: the 32-bit constants.
const STEP: f32 = 0.3;
const WHEEL_CLEARANCE: f32 = 0.3;
const OVERLAP_FACTOR: f32 = 0.99;
const EDGE_ALLOWANCE: f32 = 0.15;
const MINIMUM_GAP: f32 = 0.15;

/// V10: the crawl offsets of a finished vehicle, sorted, with positions too close to an earlier one removed.
pub fn crawl_offsets(script: &VehicleScript) -> Vec<f32> {
    let mass_centre_z = script.center_of_mass_offset[2];
    let length = script.extents[2];
    let front = mass_centre_z + length / 2.0;
    let rear = mass_centre_z - length / 2.0;
    let model_z = script.models.first().map_or(0.0, |m| m.offset[2]);
    let left_wheels = || {
        script
            .wheels
            .iter()
            .chain(&script.crawl_through_wheels)
            .filter(|w| is_left(w))
    };
    let blocked = |z: f32| {
        script.wheels.iter().filter(|w| is_left(w)).any(|w| {
            (model_z + w.offset[2] - z).abs() < (w.radius + WHEEL_CLEARANCE) * OVERLAP_FACTOR
        })
    };
    let mut positions = Vec::new();
    for wheel in left_wheels() {
        for i in 0..POSITIONS_PER_WHEEL {
            let steps = STEP * f32::from(i);
            let ahead = model_z + wheel.offset[2] + wheel.radius + WHEEL_CLEARANCE + steps;
            if ahead + STEP <= front && !blocked(ahead) {
                positions.push(ahead);
            }
            let behind = model_z + wheel.offset[2] - wheel.radius - WHEEL_CLEARANCE - steps;
            if behind - STEP >= rear && !blocked(behind) {
                positions.push(behind);
            }
        }
    }
    normalise(positions, length, mass_centre_z)
}

fn is_left(wheel: &Wheel) -> bool {
    wheel
        .id
        .as_deref()
        .is_some_and(|id| id.contains(LEFT_SIDE_TEXT))
}

/// V10: positions become shares of the vehicle length, sorted; a position less than the minimum gap from an
/// earlier one is removed.
fn normalise(positions: Vec<f32>, length: f32, mass_centre_z: f32) -> Vec<f32> {
    let span = length + STEP;
    let mut shares: Vec<f32> = positions
        .into_iter()
        .map(|v| (length / 2.0 + EDGE_ALLOWANCE + v - mass_centre_z) / span)
        .collect();
    shares.sort_by(f32::total_cmp);
    let mut kept = 0;
    while kept < shares.len() {
        let anchor = shares[kept];
        let mut later = kept + 1;
        while later < shares.len() {
            if (shares[later] - anchor).abs() * span < MINIMUM_GAP {
                shares.remove(later);
            } else {
                later += 1;
            }
        }
        kept += 1;
    }
    shares
}
