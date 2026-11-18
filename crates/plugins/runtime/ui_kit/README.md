# pz-ui-kit

Our own interface library for the debug tools and the fallback menu: the Lua widget set `pzr.ui`, written as real `.lua` files of the shipped module
`ui`. The module loader of `pz-modules` finds, orders and runs them in a client's Lua VM; this package has no code of its own and reads no manifest. Spec: `spec/ui/debug-framework.md` (task DBG-A1a), rules DF1 to DF16 and DF19; the owner's decisions of 2026-11-15
(our own framework, real Lua files in a module folder, never long strings in `.rs`).

## What is here

| Path | What |
|---|---|
| `lua/modules/ui/module.toml` | the module `ui` of `spec/mods/pzr-layout.md`: namespace, load time `demand`, and a short `[lua] order` (the files that must come first and last; the rest follow in the default order) |
| `lua/modules/ui/lua/client/*.lua` | the library: `theme` (fonts, the unit `u`, the metrics, two colour themes, the contrast function), `text` (the measure cache), `protect` (errors stay inside the widget), `draw` (rectangles, borders, text, drawn glyphs, the paired clip), `layout` (two-pass layout), `widget` (the base), `container` (`column`, `row`, `panel`), `label`, `button`, `scroll`, `layout_file` (`pzr/ui-layout.ini`), `window`, `ui` |
| `tests/` | `ui_kit_widgets`, `ui_kit_wheel`, `ui_kit_clip_pairing`, `ui_kit_layout_file`, `ui_kit_builtin_font`, `ui_kit_theme`; headless: a Lua VM over an empty world, frames with the pointer routing, the draw list asserted, no install and no GPU |
| `examples/window_picture.rs` | paints the windows offscreen with the interface painter and writes PNG files (`cargo run -p pz-ui-kit --example window_picture -- OUT_DIR`); no window |
| `examples/idle_cost.rs` | the draw cost of idle windows |

## How a window works

A window is one root element of the interface tree (`UIElement.new`, consumes the mouse, always on top). Its widgets are Lua objects in a tree the window
lays out, draws and hit-tests itself, so a window of a thousand widgets is one engine element. A widget field may hold a function that answers the value
(`text = function() return ... end`), so a window shows live state. A draw or a handler runs in a protected call; a raise is logged once for each call
site, counted in `pzr.ui.errors`, and the widget draws as a red outline with its id. Every clip is paired with a clear even when the draw raised.

```lua
local ui = pzr.ui
ui.window({ id = 'tools', title = 'Tools', x = 40, y = 40, w = 300, h = 200,
  content = ui.column({ padding = 8, gap = 4,
    ui.label({ text = function() return 'time: ' .. tostring(getTimestampMs()) end }),
    ui.button({ text = 'Reset', on_click = function() print('reset') end }) }) })
```

Metrics (`pzr.ui.theme.metrics`) follow from the unit `u`, the body font's line height: row `u + 4`, padding `u / 2`, gap `max(2, u / 4)`, title bar `u + 8`,
scroll bar `max(10, u * 3 / 4)`, handle minimum `2u`. The built-in font has a line height of 16 at the first scale, 32 at the second and 48 at the third;
the font-size level and `pzr.ui.theme.configure{ scale = n }` pick it when the install's fonts are not loaded.

## Differences from the spec text (the registry rows are in `docs/parity/deviations.md`)

- A raised window leaves the root list and joins it again (D901): the engine keeps the order of always-on-top roots whatever `bringToTop` asks.
- A layout file that cannot be read is copied to `pzr/ui-layout-bad.ini`, not renamed (D906): the Lua has no rename call.
- The module is a shipped module (`spec/mods/pzr-layout.md` PM1.9): `cargo xtask bundle` puts its files in the release with the hash list, the start check compares them, and the chunk names are `pzr/ui/client/<file>`.

## What the slice does not have yet

`grid`, `split`, `tabs`, the input and choice widgets (task DBG-A2), the data widgets (A3), key focus and Escape (A2), the button repeat, the `pzr.debug`
launcher and the gating of the global `pzr` (A4), the fallback menu (A5), the picture self-test and the author's page (A7). The layout file is written by the
quiet-second rule; the write at exit needs an exit hook the host does not offer the library yet.

## Cost of an idle window

Measured with `examples/idle_cost.rs` on the dev profile (the Lua runs in LuaJIT, the Rust around it is unoptimised), the headless client: **0.32 ms a
frame for one window** of a button row and a scroll area with twelve rows (128 draw items), **3.6 ms for ten**. The figure includes the frame itself (the
update, the pointer routing, the render order). The library measures the content of every open window each frame; a closed window costs nothing (its element is invisible) and a collapsed one draws only its title bar.
No gate number is set from this yet (spec DBG-A1, DBG-A7).
