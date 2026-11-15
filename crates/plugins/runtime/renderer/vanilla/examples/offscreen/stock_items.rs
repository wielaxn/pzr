//! The floor items a golden run listed in a scene's sidecar, which the picture then draws (spec `spec/render/items-on-surfaces.md` I6: the items of
//! a stock world are random per run, so a scene is compared with the items of the run it is compared against).

use std::path::PathBuf;

use pz_render_shared::scene::{SceneObject, SceneObjectKind, Shot};

/// What starts the listing of a floor item among the objects of a square.
const ITEM_OBJECT: &str = "WorldInventoryItem";

/// The shot with the floor items of the first golden run that holds its sidecar, in place of its own; as it is when no run does.
pub fn with_stock_items(
	shot: &Shot,
	run_dirs: &[PathBuf],
) -> Result<Shot, String> {
	let mut shot = shot.clone();
	let Some(dir) =
		run_dirs.iter().find(|dir| dir.join(format!("{}.json", shot.shot_name)).exists())
	else {
		return Ok(shot);
	};
	let path = dir.join(format!("{}.json", shot.shot_name));
	let text = std::fs::read_to_string(&path)
		.map_err(|e| format!("cannot read {}: {e}", path.display()))?;
	let sidecar: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
	shot.objects.retain(|object| !matches!(object.kind, SceneObjectKind::Item { .. }));
	for row in sidecar["visibility"]["squares"].as_array().into_iter().flatten() {
		let number = |i: usize| row[i].as_i64().unwrap_or(0) as i32;
		let Some(objects) = row.get(7).and_then(|list| list.as_str()) else {
			continue;
		};
		for object in objects.split('|').filter(|object| object.starts_with(ITEM_OBJECT)) {
			if let Some(item) = item_of(object, (number(0), number(1), number(2))) {
				shot.objects.push(item);
			}
		}
	}
	Ok(shot)
}

/// One listed item (`WorldInventoryItem:1.000:1.000#it=Base.X;wx=0.5;wy=0.5;wz=0.3;rot=90.0`) on its square.
fn item_of(
	listed: &str,
	square: (i32, i32, i32),
) -> Option<SceneObject> {
	let fields = listed.split_once('#')?.1;
	let value =
		|key: &str| fields.split(';').find_map(|field| field.strip_prefix(key)?.strip_prefix('='));
	let number = |key: &str| value(key)?.parse::<f64>().ok();
	Some(SceneObject {
		kind_name: "item".to_owned(),
		x: square.0,
		y: square.1,
		z: square.2,
		kind: SceneObjectKind::Item {
			full_type: value("it")?.to_owned(),
			at: (number("wx")?, number("wy")?),
			height: number("wz")?,
			turn_degrees: number("rot"),
		},
	})
}
