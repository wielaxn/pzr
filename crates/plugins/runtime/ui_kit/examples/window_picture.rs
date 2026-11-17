//! Paints the library's windows offscreen (no window, no sound, no install) and writes PNG files to look at:
//! `cargo run -p pz-ui-kit --example window_picture -- OUT_DIR`. One picture for each theme, with every widget of the first slice, a window that was
//! collapsed, and a scroll area with a bar.
//!
//! Needs a device (any Vulkan adapter, a software one included); without one it says so and writes nothing.

#[allow(dead_code, reason = "the example uses part of the test fixture")]
#[path = "../tests/support/mod.rs"]
mod support;

use std::path::PathBuf;

use pz_render_shared::gpu::{AdapterPreference, GpuContext};
use pz_render_shared::output::write_png_file;
use pz_render_ui::UiScreen;

const SIZE: (u32, u32) = (760, 460);

const SCENE: &str = "
local ui = pzr.ui
local function item(i) return ui.label({ id = 'row' .. i, text = 'Row number ' .. i .. ' of the list', colour = (i % 3 == 0) and 'text_dim' or 'text' }) end
local rows = {} for i = 1, 24 do rows[i] = item(i) end
ui.window({ id = 'a', title = 'Buttons and labels', x = 20, y = 20, w = 300, h = 200, content = ui.column({ padding = 8, gap = 6,
	ui.label({ text = 'A window made of the library', colour = 'accent' }),
	ui.panel({ title = 'A panel', border = true, ui.row({ gap = 6,
		ui.button({ id = 'one', text = 'One' }), ui.button({ id = 'two', text = 'Two', toggle = true, value = true }), ui.button({ id = 'off', text = 'Off', enabled = false }),
		ui.button({ glyph = 'plus' }), ui.button({ glyph = 'minus' }), ui.button({ glyph = 'gear' }) }) }),
	ui.row({ gap = 6, ui.label({ text = 'fill', width = 'fill' }), ui.button({ text = 'OK', width = 60 }) }),
}) })
ui.window({ id = 'b', title = 'A scroll area', x = 340, y = 40, w = 240, h = 220, content = ui.scroll({ id = 's', width = 'fill', height = 'fill',
	content = ui.column({ width = 'fill', children = rows }) }) })
ui.window({ id = 'c', title = 'Collapsed', x = 20, y = 260, w = 200, h = 120, collapsed = true, content = ui.label({ text = 'hidden' }) })
ui.window({ id = 'd', title = 'Closable, resizable', x = 200, y = 300, w = 260, h = 120, content = ui.row({ padding = 8, gap = 8,
	ui.panel({ width = 'fill', border = true, ui.label({ text = 'left' }) }), ui.panel({ width = 'fill', border = true, title = 'right', ui.label({ text = 'right' }) }) }) })
";

fn main() {
	let out: PathBuf = std::env::args().nth(1).map_or_else(|| PathBuf::from("."), PathBuf::from);
	let Ok(context) = GpuContext::open(AdapterPreference::Automatic) else {
		eprintln!("no device: nothing painted");
		return;
	};
	std::fs::create_dir_all(&out).expect("the output folder");
	for theme in ["dark", "light"] {
		let kit = support::kit();
		kit.run(&format!("pzr.ui.theme.configure({{ theme = '{theme}' }})"));
		kit.run(SCENE);
		kit.run("pzr.ui.windows.b.content:wheel({ win = pzr.ui.windows.b, el = pzr.ui.windows.b.el, ox = 0, oy = 0 }, 100, 100, 1)");
		kit.frames(4);
		let textures = kit.client().textures.borrow().install_textures();
		let mut screen = UiScreen::new(&context, SIZE);
		screen.paint(&kit.client().finished_frame.borrow(), &textures);
		let picture = screen.read_back().expect("the picture reads back");
		let png = picture.to_png().expect("a PNG");
		let path = out.join(format!("ui_kit_{theme}.png"));
		write_png_file(&path, &png).expect("written");
		println!("{}", path.display());
	}
}
