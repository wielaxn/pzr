//! Where along a vehicle a character can crawl in (spec vehicles.md V10). All arithmetic is 32-bit, one
//! operation at a time as written.

use pz_data_vehicles::{VehicleScript, Wheel};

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

#[cfg(test)]
mod tests {
	use pz_content::{LoadedScripts, load_script_texts};
	use pz_data::script::ScriptFile;
	use pz_data_vehicles::VehicleScript;

	use super::crawl_offsets;

	fn vehicles(text: &str) -> LoadedScripts {
		let file = ScriptFile {
			source_id: "pz-vanilla".to_owned(),
			relative_path: "v.txt".to_owned(),
			path: "v.txt".into(),
		};
		load_script_texts(&[(file, format!("module Base {{ {text} }}"))])
	}

	fn vehicle<'l>(loaded: &'l LoadedScripts, name: &str) -> Option<&'l VehicleScript> {
		loaded
			.vehicles
			.vehicles
			.iter()
			.find(|v| v.identity.name == name)
	}

	#[test]
	fn crawl_offsets_match_the_oracle_for_an_invented_vehicle() {
		// Expected values: explore run 20261103T185106Z-195bcb, vehicle ZzV29Crawl.
		let loaded = vehicles(
			"vehicle Crawl { model { scale = 1, offset = 0 0 0.1, } extents = 1.2 1 5, centerOfMassOffset = 0 0 0.2, \
	         wheel ZzFrontLeft { offset = 0.5 0 1.5, radius = 0.3, } wheel ZzFrontRight { offset = -0.5 0 1.5, radius = 0.3, } \
	         wheel ZzRearLeft { offset = 0.5 0 -1.5, radius = 0.3, } \
	         crawlThroughWheel ZzMidLeft { offset = 0.5 0 0, radius = 0.1, } crawlThroughWheel ZzMidRight { offset = -0.5 0 0, radius = 0.1, } }",
		);
		let expected: [f32; 9] = [
			0.084_905_68,
			0.311_320_72,
			0.349_056_63,
			0.405_660_4,
			0.481_132_06,
			0.537_735_8,
			0.594_339_55,
			0.650_943_4,
			0.877_358_56,
		];
		assert_eq!(crawl_offsets(vehicle(&loaded, "Crawl").unwrap()), expected);
	}
}
