# Harness data_misc_formats

Exact-tier harness for the small formats of `spec/data/misc-formats.md` (ledger row `data.misc.formats.001`):

| Case | Engine | Compared with |
|---|---|---|
| `profanity_main` | the word check (`profanityFilterCheck`, `checkServerName`) over the 3,748 inputs of the oracle's test generator (fixed seed), from the install's three English lists | golden run `20261103T201829Z-ff6da8`, line by line: flagged and message |
| `profanity_mod_list` | the same with a mod's replacement black list (`zzmbadword`, `frobnicate`) | golden run `20261103T202900Z-1e393a` (8 inputs) |
| `workshop_tags` | `WorkshopTags.txt` | the `TAGS` line of run `20261103T203731Z-f36afc` (31 tags in file order) |
| `tracer` | the 24 numbers of each of the 8 stock `bullet_tracer_effect_*.txt` files | the same files read in the compare script by the spec's rules (O1, T3, T4); client-only, no oracle |
| `sprite_padding` | stock `SpritePaddingSettings.xml`, the built-in defaults, a broken file | the values the spec states (S1, S3) |

```
engine:  cargo run -p pz-data --release --example formats_probe -- misc   (.local/engine/data_misc_formats.jsonl)
compare: python3 tools/parity/data_misc_formats/compare.py [--only ID,ID]
check:   python3 tools/parity/data_misc_formats/compare.py --self-test
runner:  python3 tools/parity.py run data_misc_formats
```

`gen_inputs.py` runs first (a probe step): it writes the test strings with the oracle's own generator
(`tests/oracle/misc/profanity_ref.py gen`, deterministic) and builds the invented mod with the replaced list.

## Weaknesses

- Not covered: fonts, shaders, the gamepad database, legacy text meshes, `workshop.txt` (spec sections 5 to 12 and
  mods-layout section 8); masking of speech (PF8, no Lua path).
- The tracer defaults and the sprite padding defaults are source-only values of the spec; the stock files agree with them
  where they leave a key out.
