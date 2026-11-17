//! A widget that raises inside a clip leaves the clip cleared (spec DF7; task DBG-A1a): an unpaired clip would black out the frames that follow, because the
//! painter's clip outlives the frame. The raise is logged once for each call site and counted, and the widget draws as a red outline with its id.

#[allow(dead_code, reason = "the shared fixture also serves the other tests")]
mod support;

use pz_ui::ClipEdit;
use support::kit;

const BAD_WIDGET: &str = "local ui = pzr.ui local Bad = ui.class() \
	function ui.bad(fields) return ui.Widget.make(Bad, fields) end \
	function Bad:content_size() return 40, 20 end \
	function Bad:draw(ctx) ui.draw.with_clip(ctx.el, ctx.ox + self.x, ctx.oy + self.y, self.w, self.h, function() error('draw failed') end) end \
	function Bad:on_press(win) error('press failed') end \
	function Bad:on_release(win, lx, ly, button, inside) end";

fn counts(kit: &support::Kit) -> (usize, usize) {
	let clips = kit.clips();
	let opened = clips.iter().filter(|c| matches!(c, ClipEdit::Rectangle(_))).count();
	let cleared = clips.iter().filter(|c| matches!(c, ClipEdit::Clear)).count();
	(opened, cleared)
}

#[test]
fn a_widget_that_raises_inside_a_clip_leaves_the_clip_cleared_and_the_window_goes_on() {
	let kit = kit();
	kit.run(BAD_WIDGET);
	kit.run(
		"local ui = pzr.ui local rows = {} for i = 1, 20 do rows[i] = ui.label({ text = 'row ' .. i }) end \
		 BAD = ui.bad({ id = 'bad', width = 40, height = 20 }) \
		 W = ui.window({ id = 'clipped', x = 10, y = 20, w = 200, h = 100, content = ui.scroll({ id = 's', width = 'fill', height = 'fill', \
		 content = ui.column({ width = 'fill', BAD, ui.column({ children = rows }) }) }) })",
	);
	kit.frames(3);
	let (opened, cleared) = counts(&kit);
	assert!(
		opened >= 2,
		"the scroll area's clip and the failing widget's own clip were set: {opened}"
	);
	assert_eq!(opened, cleared, "every clip set is paired with a clear");
	assert_eq!(kit.number("return #pzr.ui.errors.list"), 1.0, "logged once for the call site");
	assert!(kit.number("return pzr.ui.errors.count") >= 2.0, "counted at every frame");
	assert!(
		kit.text("return pzr.ui.errors.list[1].where").starts_with("clipped/bad"),
		"filed under the window and the widget"
	);
	let red = kit.rectangles().iter().filter(|r| r.4[0] > 200 && r.4[1] < 140).count();
	assert!(red >= 4, "the widget draws as a red outline: {red}");
}

#[test]
fn a_handler_that_raises_is_protected_and_the_press_goes_on() {
	let kit = kit();
	kit.run(BAD_WIDGET);
	kit.run(
		"BAD = pzr.ui.bad({ id = 'bad', width = 40, height = 20 }) \
		 W = pzr.ui.window({ id = 'handlers', x = 10, y = 20, w = 200, h = 100, content = pzr.ui.column({ padding = 0, BAD }) })",
	);
	kit.frames(3);
	kit.click_at(20.0, 50.0);
	assert!(kit.number("return pzr.ui.errors.count") >= 1.0);
	assert!(kit.flag("return W.open"));
}
