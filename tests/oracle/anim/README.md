# Model and animation oracle checks (spec writer, 2026-11-08)

Specs: `spec/render/models-*.md`, `spec/render/animation-*.md`; ledger `spec/ledger/anim.tsv`. Python 3.11+, numpy and Pillow; reads the oracle install through `.local/config.toml`
and golden runs under `.local/golden/`. Nothing here is game material.

| Script | What it checks | Spec rules |
|---|---|---|
| `check_formats.py [--json OUT]` | decodes all 6,149 model and animation files with `tools/oracle/pzmodel_read.py`; counts, tick rates, durations, skins, FBX settings | MF1 to MF8, AC1 to AC6 |
| `check_assets.py` | body skins, masks, blood masks, clothing item counts, body-location Lua counts, shader files | MM1 to MM6, MA3 |
| `check_root_motion.py` | clip root travel x 1.6 x node speed against the measured player and zombie speeds | AC15 to AC17b |
| `check_ease.py RUN` | the weight ease function against the stock server's own values (`ease_probe.lua`, scenario explore) | AC13, AS-E |
| `check_chardepth.py RUN [--scene r_char_depth]` | winner (body or wall) at every overlap pixel of a character and a depth-pictured wall piece; fits the model-to-tile offset | MS6, MS7 |
| `check_charsize.py RUN` | body and shadow size at nine zooms (scene `r_char_zoom`) | MS4, MS13 |
| `check_charfaces.py RUN` | idle silhouettes in eight facings (scenes `r_char_face_*`) | MS13, models-assembly |
| `trace_report.py FOLDER` | blend times, node switches and track weights from `trace_locomotion.lua` (client_motion run) | AS13, AS14, AC13 |
| `check_node_rise.py [--no-entries] [--include-obstacles] [--json OUT]` | rebuilds the weight of every locomotion and turn node from the entries (rise and fall times, last entry found wins, clip entries) over the golden player-motion logs; 6,094 of 6,094 rises agree | AS30 to AS38 |
| `dump_transitions.py [--set S] [--to N] [--from N] [--state S] [--kinds]` | the table of the transition entries of the install (from, to, clip, blend in, blend out, speed, conditions) | AS14, AS30 to AS37 |
| `anim_nodes.py` | helper: the node files with `x_extends` resolved, conditions, node selection, the entry search | AS11, AS14 |
| `zombie_probe0.lua` | experiment E54 (server zombie animator answers) | AP17 |

Scenes are written by `tools/oracle/screen_scenes/make_char_scenes.py` and run with `tools/oracle/screens.py` (`--scene r_char_depth ...`); the client trace runs with
`tools/oracle/client_motion.py --script tests/oracle/anim/trace_locomotion.lua`. Both take the shared client lock `.local/client.lock`.
