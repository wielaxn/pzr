//! The highlight and outline flags of an object through Lua (spec `render/object-highlight.md` OH1 to OH7): the overloads of the setters and what the getters
//! answer, over renders, per player, and the list of highlighted objects the pictures take.

mod sim_lua;

use std::collections::BTreeMap;
use std::rc::Rc;

use pz_lua::Value;
use pz_lua_classes::support::client::sprite_book::SpriteDefinitions;
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog};
use pz_world::{HighlightLook, ObjectHighlight, ObjectKind, SharedTerrain, SquarePos};
use sim_lua::{Engine, Inputs, engine};

#[derive(Debug)]
struct InventedSprites;

impl SpriteDefinitions for InventedSprites {
	fn properties_of(
		&self,
		name: &str,
	) -> Option<BTreeMap<String, String>> {
		let pairs: &[(&str, &str)] = match name {
			"counter_0" => &[("container", "counter")],
			_ => return None,
		};
		Some(pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect())
	}
}

/// A square at (10,10) with a floor, a counter and a door; a bare floor square at (11,10).
fn map() -> SharedTerrain {
	let catalog = flat_catalog(&[
		("floor_0", &["solidfloor"], &[]),
		("counter_0", &[], &[]),
		("door_0", &[], &[]),
	]);
	let mut world = FlatWorld::new(catalog);
	world = world.with_square(
		(10, 10, 0),
		&[
			FlatObject::plain("floor_0"),
			FlatObject::plain("counter_0"),
			FlatObject::of_kind("door_0", ObjectKind::Door),
		],
	);
	world = world.with_square((11, 10, 0), &[FlatObject::plain("floor_0")]);
	SharedTerrain::new(world)
}

fn started() -> Engine {
	let inputs = Inputs {
		sprites: Some(Rc::new(InventedSprites)),
		..Inputs::without_items()
	};
	let engine = engine(&inputs).expect("the engine starts");
	engine.host.set_terrain(map());
	engine
}

fn text_of(value: &Value) -> String {
	match value {
		Value::Number(n) => n.to_string(),
		Value::Bool(flag) => flag.to_string(),
		Value::Nil => "nil".to_owned(),
		other => other.as_text().unwrap_or_default(),
	}
}

fn run(
	engine: &Engine,
	body: &str,
) -> Vec<String> {
	engine
		.lua
		.eval(body, "=object-highlight")
		.unwrap_or_else(|e| panic!("{e}"))
		.iter()
		.map(text_of)
		.collect()
}

const COUNTER: &str = "local counter = getCell():getGridSquare(10, 10, 0):getObjects():get(1)";

#[test]
fn a_highlight_set_without_a_render_count_lasts_a_highlight_with_the_count_true_does_not() {
	let engine = started();
	let r = run(
		&engine,
		&format!(
			"{COUNTER}
		counter:setHighlighted(true, false)
		local lasting = counter:isHighlighted()
		counter:setHighlighted(false, false)
		counter:setHighlighted(true, true)
		local once = counter:isHighlighted()
		return lasting, once, counter:isHighlighted(0), counter:isHighlighted(3)"
		),
	);
	assert_eq!(r, ["true", "true", "true", "true"]);
	let first = engine.host.highlights_for_render();
	let second = engine.host.highlights_for_render();
	let third = engine.host.highlights_for_render();
	assert_eq!(
		(first.objects.len(), second.objects.len(), third.objects.len()),
		(1, 0, 0),
		"a flag set once for one render is drawn in one picture (spec OH10)"
	);
	let r = run(
		&engine,
		&format!(
			"{COUNTER} return counter:isHighlighted(), counter:isHighlighted(0), counter:isHighlighted(1), counter:isHighlighted(2), counter:isHighlighted(3)"
		),
	);
	assert_eq!(r, ["false"; 5]);
}

#[test]
fn the_overloads_with_a_player_index_set_that_player_and_the_one_argument_form_lasts_one_render() {
	let engine = started();
	let r = run(
		&engine,
		&format!("{COUNTER}
		counter:setHighlighted(1, true, false)
		local any, first, second = counter:isHighlighted(), counter:isHighlighted(0), counter:isHighlighted(1)
		counter:setHighlighted(true, false)
		counter:setHighlighted(0, false, false)
		local after = {{ counter:isHighlighted(), counter:isHighlighted(0), counter:isHighlighted(1), counter:isHighlighted(2) }}
		counter:setHighlighted(false, false)
		counter:setHighlighted(true)
		return any, first, second, after[1], after[2], after[3], after[4], counter:isHighlighted()"),
	);
	assert_eq!(r, ["true", "false", "true", "true", "false", "true", "true", "true"]);
	engine.host.highlights_for_render();
	engine.host.highlights_for_render();
	assert!(
		engine.host.highlights_for_render().objects.is_empty(),
		"the one argument form lasts one render (two takes)"
	);
}

#[test]
fn the_highlight_colour_is_yellow_green_until_set_and_each_overload_sets_all_players_or_one() {
	let engine = started();
	let r = run(
		&engine,
		&format!("{COUNTER}
		local fresh = tostring(counter:getHighlightColor())
		counter:setHighlightColor(0.1, 0.2, 0.3, 0.4)
		local all = tostring(counter:getHighlightColor())
		counter:setHighlightColor(1, 0.9, 0.8, 0.7, 0.6)
		local second, first = tostring(counter:getHighlightColor(1)), tostring(counter:getHighlightColor(0))
		counter:setHighlightColor(0, ColorInfo.new(0.9, 0.1, 0.5, 0.3))
		local object = tostring(counter:getHighlightColor())
		return fresh, all, second, first, object"),
	);
	assert_eq!(
		r,
		[
			"Color (0.9,1.0,0.0,1.0)",
			"Color (0.1,0.2,0.3,0.4)",
			"Color (0.9,0.8,0.7,0.6)",
			"Color (0.1,0.2,0.3,0.4)",
			"Color (0.9,0.1,0.5,0.3)",
		]
	);
}

// ledger: render.objects.highlight.flags.001
#[test]
fn the_outline_flags_and_the_packed_outline_colour_are_kept_per_player() {
	let engine = started();
	let r = run(
		&engine,
		&format!("{COUNTER}
		local fresh = counter:getOutlineHighlightCol(0)
		counter:setOutlineHighlight(1, true)
		local any, first, second = counter:isOutlineHighlight(), counter:isOutlineHighlight(0), counter:isOutlineHighlight(1)
		counter:setOutlineHlAttached(0, true)
		local attached = {{ counter:isOutlineHlAttached(0), counter:isOutlineHlAttached(1) }}
		counter:setOutlineHighlightCol(0.2, 0.4, 0.6, 0.8)
		local packed = counter:getOutlineHighlightCol(3)
		counter:setOutlineHighlightCol(1, 1, 0, 0, 1)
		return fresh, any, first, second, attached[1], attached[2], packed, counter:getOutlineHighlightCol(1), counter:getOutlineHighlightCol(0)"),
	);
	assert_eq!(
		r,
		["-1", "true", "false", "true", "true", "false", "-862362061", "-16776961", "-862362061"]
	);
}

#[test]
fn the_pictures_take_the_highlighted_objects_of_the_map_by_square_and_place_with_their_colour() {
	let engine = started();
	run(
		&engine,
		"local square = getCell():getGridSquare(10, 10, 0)
		local objects = square:getObjects()
		objects:get(2):setHighlighted(true, false)
		objects:get(1):setHighlightColor(0, 1, 0, 0.5)
		objects:get(1):setHighlighted(true, false)",
	);
	let taken = engine.host.highlights_for_render();
	assert_eq!(
		taken.objects,
		[
			ObjectHighlight {
				pos: SquarePos::new(10, 10, 0),
				index: 1,
				look: HighlightLook {
					tint: Some([0.0, 1.0, 0.0, 0.5]),
					outline: None,
				},
			},
			ObjectHighlight {
				pos: SquarePos::new(10, 10, 0),
				index: 2,
				look: HighlightLook {
					tint: Some([0.9, 1.0, 0.0, 1.0]),
					outline: None,
				},
			},
		]
	);
}

#[test]
fn a_flag_set_for_one_render_every_frame_is_drawn_in_every_frame() {
	let engine = started();
	for _ in 0..4 {
		run(&engine, &format!("{COUNTER} counter:setHighlighted(true, true)"));
		assert_eq!(engine.host.highlights_for_render().objects.len(), 1);
	}
}

#[test]
fn an_outline_alone_is_drawn_with_the_colour_set_and_no_tint() {
	let engine = started();
	run(
		&engine,
		&format!(
			"{COUNTER}
		counter:setOutlineHighlight(0, true)
		counter:setOutlineHlAttached(0, true)
		counter:setOutlineHighlightCol(0, 0.5, 1, 1, 1)"
		),
	);
	let taken = engine.host.highlights_for_render();
	assert_eq!(taken.objects.len(), 1);
	let look = taken.objects[0].look;
	assert_eq!(look.tint, None, "a flag that is not set draws no tint");
	let outline = look.outline.expect("outlined");
	assert!(outline.attached);
	assert!((outline.rgba[0] - 127.0 / 255.0).abs() < 1e-6);
}

// ledger: render.objects.highlight.outline.003
#[test]
fn a_selected_container_has_a_tint_and_an_outline_in_the_colour_the_pane_gives() {
	let engine = started();
	run(
		&engine,
		&format!(
			"{COUNTER}
		counter:setHighlighted(0, true, false)
		counter:setOutlineHighlight(0, true)
		counter:setOutlineHlAttached(0, true)
		counter:setOutlineHighlightCol(0, 0.98, 0.56, 0.11, 1)
		counter:setHighlightColor(0, 0.98, 0.56, 0.11, 1)"
		),
	);
	let look = engine.host.highlights_for_render().objects[0].look;
	assert_eq!(look.tint, Some([0.98, 0.56, 0.11, 1.0]));
	assert!(look.outline.is_some());
}

#[test]
fn the_blink_setters_exist_and_the_thickness_setter_is_ignored() {
	let engine = started();
	let r = run(
		&engine,
		&format!(
			"{COUNTER}
		counter:setBlink(true)
		counter:setBlink(0, true)
		counter:setOutlineHlBlink(true)
		counter:setOutlineHlBlink(1, false)
		counter:setOutlineThickness(3)
		return 'ok'"
		),
	);
	assert_eq!(r, ["ok"]);
}
