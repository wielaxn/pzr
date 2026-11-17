//! The built-in font (spec FB3; task DBG-A1a): a line height of 16 pixels at the first scale and 32 at the second, fixed-width characters, and a measure
//! that equals the width the draw call uses. The handle is accepted by the element's text calls, the text manager's measures and `UITextBox2`, and the
//! class `PzrFont` exists only once the library was loaded.

#[allow(dead_code, reason = "the shared fixture also serves the other tests")]
mod support;

use support::kit;

#[test]
fn the_line_height_is_sixteen_at_the_first_scale_thirty_two_at_the_second_and_forty_eight_at_the_third()
 {
	let kit = kit();
	for (scale, height) in [(1, 16.0), (2, 32.0), (3, 48.0)] {
		assert_eq!(
			kit.number(&format!("return getTextManager():getFontHeight(PzrFont.Builtin{scale})")),
			height
		);
		assert_eq!(
			kit.number(&format!("return getTextManager():MeasureFont(PzrFont.Builtin{scale})")),
			height
		);
	}
}

#[test]
fn the_measure_equals_the_width_the_draw_call_uses_and_every_character_has_one_step() {
	let kit = kit();
	for scale in [1, 2, 3] {
		let font = format!("PzrFont.Builtin{scale}");
		let measured =
			kit.number(&format!("return getTextManager():MeasureStringX({font}, 'Hello, world')"));
		assert_eq!(
			measured,
			f64::from(scale * (11 * 12 + 10)),
			"eleven steps and the last character's own width"
		);
		kit.run(&format!(
			"local t = {{}} ELEMENT = UIElement.new(t) t.render = function() ELEMENT:DrawText({font}, 'Hi there', 0, 0, 1, 1, 1, 1) end UIManager.AddUI(ELEMENT)"
		));
		kit.frames(2);
		let glyphs = kit.glyphs();
		assert_eq!(glyphs.len(), 7, "the space has no picture: seven letters");
		let step = (12 * scale) as f32;
		let lefts: Vec<f32> = glyphs.iter().map(|quad| quad.corners[0][0]).collect();
		assert_eq!(lefts, [0.0, 1.0, 3.0, 4.0, 5.0, 6.0, 7.0].map(|n| n * step));
		assert!(
			glyphs
				.iter()
				.all(|quad| quad.corners[2][1] - quad.corners[0][1] == (16 * scale) as f32)
		);
		let drawn_width =
			glyphs.last().expect("a last glyph").corners[2][0] - glyphs[0].corners[0][0];
		assert_eq!(
			kit.number(&format!("return getTextManager():MeasureStringX({font}, 'Hi there')")),
			f64::from(drawn_width)
		);
		kit.run("UIManager.RemoveElement(ELEMENT)");
		kit.frames(2);
	}
}

#[test]
fn a_text_box_takes_the_handle_and_writes_in_the_font() {
	let kit = kit();
	kit.run(
		"BOX = UITextBox2.new(PzrFont.Builtin2, 5, 5, 200, 40, 'text', false) BOX:setEditable(true) BOX:setFont(PzrFont.Builtin2) BOX:SetText('Box') BOX:setHasFrame(true) UIManager.AddUI(BOX)",
	);
	kit.frames(3);
	let glyphs = kit.glyphs();
	assert!(!glyphs.is_empty(), "the box draws its text with the built-in font");
	assert!(
		glyphs.iter().all(|quad| quad.corners[2][1] - quad.corners[0][1] == 32.0),
		"at the second scale"
	);
}

#[test]
fn the_handle_prints_as_its_name_and_the_class_is_absent_without_the_library() {
	let kit = kit();
	assert_eq!(kit.text("return tostring(PzrFont.Builtin1)"), "PzrBuiltin1");
	let normal = pz_lua::Lua::new(pz_lua::LuaOptions::default()).expect("a plain VM");
	let values = normal.eval("return PzrFont == nil, pzr == nil", "=plain").expect("runs");
	assert!(matches!(values.as_slice(), [pz_lua::Value::Bool(true), pz_lua::Value::Bool(true)]));
}
