# Harness ui_credits

The credits screen of the main menu (CREDITS button): the lists it shows, the text it builds, how the text scrolls, what its controls do, and the way out.
Spec: the element tree rules for `onResize` and the scroll (`spec/ui/element-tree.md` T6 to T8, T35) and the translator credits (`spec/data/translations.md` C1).
Found by the owner's note of 2026-11-11 ("the credits screen does not scroll"); the causes are in the roadmap log.

```
python3 tools/parity.py run ui_credits
cargo run -p pz-lua-api --release --example ui_input_probe -- --scripts D_credits_scroll.lua,D_credits_translators.lua --out /tmp/ui_credits
python3 tools/parity/ui_credits/compare.py --engine /tmp/ui_credits
python3 tools/parity/ui_credits/compare.py --self-test
python3 tools/gen_credits/gen_credits.py        # the credits lists the engine answers, from the newest stock run
```

## Engine side

`ui_input_probe` boots the client role to the main menu and runs the two probe scripts of `tests/oracle/ui/probes` with the runner `engine_runner.lua`.
`D_credits_scroll.lua` reads the credits lists through the class calls, clicks CREDITS and samples the screen every frame for 240 frames, every 30 frames for 300 more,
then presses Pause, the speed button five times, the wheel, six keys and a click outside, jumps near the end of the text, and presses Escape.
`D_credits_translators.lua` asks the two translator calls what they answer and how the answers can be walked.

## Oracle side (recorded runs under `.local/ui`, never committed)

The newest run of the stock client (`python3 tools/oracle/ui_oracle.py --accept-tos --label credits --script tests/oracle/ui/probes/D_credits_scroll.lua`, and the same
for `D_credits_translators.lua`; behind `tools/oracle/resource_guard.py run --role ui`). The lists of the credits live in the game's code, not in a data file, so the engine reads
`.local/credits/credits.tsv`, which `tools/gen_credits/gen_credits.py` writes from the `data` row of the first run.

## What is compared

See the top of `compare.py`: lists, translator call shapes, the screen when it opens, the scroll every frame aligned on the end of the fade, each control's effect on the scroll step,
the last positions at the end of the text, and the way out.

## Measured (stock, 60 frames a second, window 1280 by 720)

- The text fades in over 95 frames (0.01 a frame from 0.05), then scrolls up one pixel a frame; the panel is 720 high and the text 20,573 pixels (1,059 lines), so the whole text takes 5 minutes 55 seconds.
- Pause stops it (the button says Resume). The speed button goes round three states: `>` one pixel a frame up the text, `>>` five, `<` one back down the text. Wheel, keys and a click outside do nothing.
- At the end the scroll stops at the last position (text height minus 720) and stays; the text does not loop. Escape hides the screen, fades to zero and goes back to the menu.
- Sound (one stock run with the audio trace, 300 frames of the credits and the way out): the credits start and stop no sound event of their own; the menu music (`event:/Music/Main`, started at boot) plays on, and the CREDITS click and its hover are the UI events `event:/UI/Click` and `event:/UI/Highlight`. The clicks on the Pause and speed buttons were not traced (open item for the audio pass).
