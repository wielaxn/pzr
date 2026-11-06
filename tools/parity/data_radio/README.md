# Harness data_radio

Harness for the radio data XML (ledger row `data.radio.data.001`, spec `spec/data/radio-data.md`): which files are read and
in what order, the acceptance rules for files, broadcasts and exit options, line text (through the translation table),
colours, effect strings and the custom air time token, registration by frequency (replacement and duplicates), and the
failure of the whole set-up on a bad channel.

```
engine:  cargo run -p pz-data-text --release --example data_text_probe -- radio   (.local/engine/data_radio.jsonl)
compare: python3 tools/parity/data_radio/compare.py [--only ID,ID] [--show N]
check:   python3 tools/parity/data_radio/compare.py --self-test
runner:  python3 tools/parity.py run data_radio
```

`cases.tsv`: `stock` (the game's file; golden dump `20261103T203656Z-f58ff8`), `raa` (stock plus the 17-file fixture mod
`RaA`, 226 file channels; `20261103T204021Z-0a3b70`), `rax1` and `rax2` (a bad category and a missing attribute: the engine
must register nothing), `rat` (translated lines with the custom air time token), `draws_stock` and `draws_raa` (the
engine builds the world 40 times with different seeds).

Compared exactly with the dump lines `C`, `N`, `S`, `X`, `B`, `L`: the order of channels, every channel field, every
script, exit option, broadcast and line (text, 32-bit colour, effects, custom air time flag and time). The channel the
shipped Lua adds for the emergency broadcast system is not in the files and is left out of the comparison. The advert
segments are statistical: the share of eligible broadcasts that get a segment (75 of 101) and the share placed before
(50 of 101), the loop counts (uniform from `loopmin` to `loopmax - 1`), each at 5 sigma, plus the eligible broadcast
counts of the spec (614, 620) and that every segment the oracle drew sits on a broadcast the engine finds eligible.

## Weaknesses

- Airing (which line plays when, the meaning of the effect codes) and saved channel positions are not specified and not
  implemented. The unused legacy `.txt` translation files are not read.
- The advert segment choice among the advert script's broadcasts is uniform in the engine (spec: source only).
