# Harness ui_text

Interface step U3: the text of the interface, headless: translations and the language list, the colour classes and the colour table, the fonts and
their measures, wrapping, the text object, the textures' lookup and their properties. Spec: `spec/ui/fonts-and-text.md` (F1 to F25),
`spec/ui/textures.md` (X1 to X23), `spec/ui/translations.md`, `spec/data/translations.md`, `spec/ui/core-and-misc-api.md`, `spec/ui/scaling.md`. Plan:
`docs/plans/agent-queue.md`, "User interface".

```
python3 tools/parity.py run ui_text
cargo run -p pz-client --release --example ui_draw_probe -- --out /tmp/ui_text --scripts B_font_metrics.lua,B_font_missing_glyph.lua,B_wrap_text.lua,B_text_draw.lua,B_textdraw_object.lua,B_l10n_ui.lua,B_color_objects.lua,B_texture_lookup.lua,B_texture_props.lua,B_texture_icons2.lua,B_item_icons.lua,B_names_census.lua,B_cn_glyphs.lua
cargo run -p pz-client --release --example ui_draw_probe -- --out /tmp/ui_text_cn --language CN --scripts B_font_metrics.lua,B_l10n_ui.lua,B_cn_glyphs.lua,B_wrap_text.lua,B_font_missing_glyph.lua
python3 tools/parity/ui_text/compare.py --engine /tmp/ui_text --engine-cn /tmp/ui_text_cn
python3 tools/parity/ui_text/compare.py --self-test
```

## Engine side

`ui_draw_probe` (an example of `pz-client`, also the engine side of `ui_draw`) boots the client role of the Lua host to the main menu with the option
`language` given by `--language` (default EN), runs the oracle's probe scripts frame by frame and writes the rows in the stock probe mod's format and the
pictures a script asks for. The language selects the translation tables (`getText`), the language list and the font files (`media/fonts/<LANG>/fonts.txt`).

## Oracle side (recorded runs under `.local/ui`, never committed)

The newest stock probe run that holds each script (`*-probes-*`), and the stock run with the language CN (`*-langCN-*`, the only language the stock was
recorded in besides English). Taking another: `python3 tools/oracle/ui_oracle.py --accept-tos --label X --option language=FR --script tests/oracle/ui/probes/B_l10n_ui.lua`.

## What is compared

1. The verdict of every row of `check_B.py` that the engine run observes against the same row on the merged stock runs: 39 rows observed, 0 FAIL
   (the one row left out is excused, see below).
2. The same for the CN run against the stock's CN run: 20 rows observed, 0 FAIL.
3. Every picture: the text, the characters a font lacks, the CN sample, the icon boxes, the text object (limits: RMSE 2.0, changed 0.2 percent, SSIM 0.998).

`expected.txt` lists what the harness cannot judge yet; a listed entry that matches the stock fails the run as stale, so the list can only shrink.
