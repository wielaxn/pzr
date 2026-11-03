# Radio data experiments (oracle)

Behind `spec/data/radio-data.md`. Mods are `RaA` (a fixture of 17 files: replacement, duplicates, bad files, loops, adverts),
`RaX1`, `RaX2` (one bad channel each) and `RaT` (translated lines with the custom air time token). Scratch mods go to
`.local/scratch/tr_mods`.

```
export PZR_MODS=.local/scratch/tr_mods
python3 tests/oracle/radio/gen_dump_probe.py .local/scratch/r1.lua                   # stock names
python3 tools/oracle/run.py --scenario explore --probe-lua .local/scratch/r1.lua --port 16481
python3 tests/oracle/radio/check_radio.py RUN                                         # 0 differences expected
python3 tests/oracle/radio/make_radio_mod.py RaA tests/oracle/radio/mods/RaA          # builds the mod incl. the .dat fixture
FILES=($(find .local/scratch/tr_mods/RaA -type f -iname '*xml*' | sort))               # zsh: arrays
python3 tests/oracle/radio/gen_dump_probe.py .local/scratch/r1_raa.lua .local/oracle-install/media/radio/RadioData.xml "${FILES[@]}"
python3 tools/oracle/run.py --scenario explore --probe-lua .local/scratch/r1_raa.lua --extra-mod .local/scratch/tr_mods/RaA --port 16481
python3 tests/oracle/radio/check_radio.py RUN <the mod xml files in the order of the spec> # see the spec's F3 for the game's order
python3 tests/oracle/translations/make_tr_mod.py RaT tests/oracle/radio/mods/RaT
python3 tools/oracle/run.py --scenario explore --probe-lua tests/oracle/radio/probes/r2_refetch.lua --extra-mod .local/scratch/tr_mods/RaT --port 16481
```

`radio_ref.py` is the reference reader of the file rules (acceptance, exit options, colours, text via the translation reference).
`survey_xml.py` and `survey2.py` print counts of the stock file. The dump probe prints tab separated lines `C` (channel), `N` (name
table), `S` (script), `X` (exit option), `B` (broadcast), `L` (line), `G` (advert play-through).
