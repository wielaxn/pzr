//! The containers of the map objects (spec `spec/sim/containers-moveables.md` C1 to C4) through the Lua API: the 1,266 container sprites of the install,
//! each made into an object by name and asked for its containers, compared with the recorded oracle results (golden run `dc_cases`). Harness:
//! `sim_containers_lua`.
//!
//! Needs the survey of the tile sprites (`.local/scratch/dc/sprites_slim.jsonl`) and the oracle run; without them the group is skipped and the harness
//! reports BLOCKED.

mod sim_lua;

use pz_probe_kit::sim_cases::{Group, finish};
use sim_lua::{Inputs, run_case_file_against, surface_list};

const HARNESS: &str = "sim_containers_lua";
/// The golden run that holds the container cases (the run of the whole `doors_containers` case file).
const GOLDEN_RUN: &str = "dc_cases";

#[test]
fn every_container_sprite_makes_the_containers_the_oracle_made() {
	let group = match Inputs::without_items().with_sprites() {
		Ok(inputs) => run_case_file_against(
			&inputs,
			&surface_list().unwrap_or_default(),
			"doors_containers",
			"containers",
			GOLDEN_RUN,
			"containers",
		),
		Err(reason) => {
			eprintln!("skipped containers: {reason}");
			Group::skipped("containers", reason)
		}
	};
	finish(HARNESS, &group);
}

/// The probe run `dc_s5` read more of each container sprite than the case file: the stove and microwave tests, where the container sits, the freezer
/// part's place and whether it starts explored. Every one of the 1,266 sprites is made here and read the same way.
#[test]
fn the_probe_reads_of_every_container_sprite_equal_the_oracles() {
	use pz_lua::Value;
	use pz_probe_kit::config::repo_root;
	use pz_probe_kit::files::read_json_lines;
	use pz_probe_kit::sim_cases::newest_run;

	let inputs = match Inputs::without_items().with_sprites() {
		Ok(inputs) => inputs,
		Err(reason) => {
			eprintln!("skipped: {reason}");
			return;
		}
	};
	let Some(rows) = newest_run(&repo_root().join(".local/golden/sim/dc_s5"))
		.and_then(|run| read_json_lines(&run.join("out.jsonl")))
	else {
		eprintln!("skipped: no golden run dc_s5");
		return;
	};
	let engine = sim_lua::engine(&inputs).expect("the engine starts");
	let sprites: Vec<&serde_json::Value> =
		rows.iter().filter(|row| row["kind"] == "csprite" && row["count"].is_number()).collect();
	assert!(sprites.len() > 1000, "the probe run lists the container sprites");
	let mut differences = Vec::new();
	for row in &sprites {
		let name = row["sprite"].as_str().expect("a sprite name");
		let script = format!(
            "local o = IsoObject.getNew(getCell():getGridSquare(10, 20, 0), '{name}', nil, false) o:createContainersFromSpriteProperties()
            local c = o:getContainer() local z = o:getContainerByIndex(1)
            if not c then return o:getContainerCount() end
            return o:getContainerCount(), c:getType(), c:isStove(), c:isMicrowave(), c:getContainerPosition(), c:getFreezerPosition(), c:isExplored(),
                z and z:getType(), z and z:getFreezerPosition(), z and z:isFreezer()"
        );
		let got = engine.lua.eval(&script, "=probe").unwrap_or_else(|e| panic!("{name}: {e}"));
		let json_of = |value: Option<&Value>| match value {
			Some(Value::Bool(flag)) => serde_json::json!(flag),
			Some(Value::Number(n)) => serde_json::json!(n),
			Some(other) => {
				other.as_text().map_or(serde_json::Value::Null, |text| serde_json::json!(text))
			}
			None => serde_json::Value::Null,
		};
		let expected = [
			("count", row["count"].clone(), json_of(got.first())),
			("type", row["type"].clone(), json_of(got.get(1))),
			("stove", row["stove"].clone(), json_of(got.get(2))),
			("micro", row["micro"].clone(), json_of(got.get(3))),
			("pos", row["pos"].clone(), json_of(got.get(4))),
			("fpos", row["fpos"].clone(), json_of(got.get(5))),
			("explored", row["explored"].clone(), json_of(got.get(6))),
			("type2", row["type2"].clone(), json_of(got.get(7))),
			("fpos2", row["fpos2"].clone(), json_of(got.get(8))),
			("freezer2", row["freezer2"].clone(), json_of(got.get(9))),
		];
		for (field, oracle, ours) in expected {
			let same = oracle == ours
				|| oracle.as_f64().is_some_and(|number| Some(number) == ours.as_f64())
				|| (row["count"] == 0 && field != "count");
			if !same {
				differences.push(format!("{name} {field}: oracle {oracle} ours {ours}"));
			}
		}
	}
	eprintln!("probe reads: {} sprites, {} differences", sprites.len(), differences.len());
	assert!(differences.is_empty(), "{:?}", &differences[..differences.len().min(10)]);
}
