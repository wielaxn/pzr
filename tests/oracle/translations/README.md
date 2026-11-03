# Translation experiments (oracle)

Probes, invented mods and checkers behind `spec/data/translations.md`. Server oracle only; invented names start with `Zz`
and the mods are `TrA`, `TrB`, `TrC`, `TrF*`. Scratch mods are built into `.local/scratch/tr_mods` and the runs go to
`.local/golden/explore/` (not committed).

```
export PZR_MODS=.local/scratch/tr_mods
python3 tests/oracle/translations/make_tr_mod.py TrA tests/oracle/translations/mods/TrA     # also TrB, TrC, TrF<form>
python3 tools/oracle/run.py --scenario explore --probe-lua tests/oracle/translations/probes/t3_mods.lua \
    --extra-mod .local/scratch/tr_mods/TrA --extra-mod .local/scratch/tr_mods/TrB --port 16481
python3 tests/oracle/translations/show.py RUN_ID            # print the probe lines
```

| Experiment | Probe | Mods | Check |
|---|---|---|---|
| T1 basics | `probes/t1_basic.lua` | none | read by eye (language state, 29 languages) |
| T2 language switch, every table | `gen_lang_probe.py OUT.lua FR` or `RO,UA,STREW,TH,CA,EN` (`--all` = every key) | none | `check_lang.py RUN` (0 differences, 98,965 lookups) |
| T3 mods | `probes/t3_mods.lua` | `TrA`, `TrB` | by eye (see spec M1 to M3) |
| T3b formatting | `probes/t3b_format.lua` | `TrB`, `TrA` (this order) | by eye (spec X1 to X5) |
| T4 map and mod texts | `probes/t4_maps.lua` (header `LANGSET = "FR"` for the French run) | `TrC` | by eye |
| T5 malformed forms | `probes/t5_badfile.lua`, forms in `forms.py` | one `TrF<form>` per run | `summarize_forms.py forms_runs.txt` |
| T6 credits, moveables, languages | `probes/t6_misc.lua` | `TrB` | by eye |
| T7 unread files | `probes/t7_unread.lua` | none | by eye |

`translator_ref.py` is a Python reference reader of the rules; `survey*.py`, `keys_en.py` print counts of the stock files
(class A read as data; counts only). `make_tr_mod.py` adds `mod.info` and the empty `AnimSets` and `actiongroups` folders the
game probes in every mod directory. Fixtures with extensions the repository refuses are generated at run time
(`tests/oracle/radio/make_radio_mod.py`).
