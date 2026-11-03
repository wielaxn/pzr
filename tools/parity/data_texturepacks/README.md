# Harness data_texturepacks

Exact-tier harness for the texture pack container and page decoding (ledger rows `assets.texturepacks.*`; spec
`spec/data/texture-packs.md`).

## Why there is no oracle run

The dedicated server does not load texture packs, and no game client may be run on this machine, so the game
cannot report sub-texture rectangles or pixels. The check is a rule-based round trip (spec "Harness"): the reference
tool `tools/oracle/pzpack.py` reads the container by the spec's rules C1 to C6 and decodes each page with Pillow, a
PNG decoder independent of ours; the engine must produce the same lines. The rectangles and names are as reliable
as the spec's container rules (they reproduce every stock pack with no trailing byte and every rectangle inside its
page and frame); the pixels are as reliable as two independent PNG decoders agreeing.

```
reference: python3 tools/oracle/pzpack.py reference --out .local/golden/texturepacks_ref/reference.jsonl   (about 5 s)
engine:    cargo run -p pz-assets --release --example assets_probe -- texturepacks   (writes .local/engine/texturepacks.jsonl)
compare:   python3 tools/parity/data_texturepacks/compare.py [--reference FILE] [--engine FILE] [--show N]
check:     python3 tools/parity/data_texturepacks/compare.py --self-test
runner:    python3 tools/parity.py run data_texturepacks
```

Reference runs of 2026-11-03: `.local/golden/texturepacks_ref/run1.jsonl` and `run2.jsonl`, byte-identical, 46221
lines.

## Engine output format (what the engine probe writes)

JSON lines, one per sub-texture of every stock pack; other kinds of line are ignored; order does not matter.

```
{"kind":"subtexture","pack":"<file name without .pack>","page":"<page name>","name":"<sub-texture name>",
 "page_w":<int>,"page_h":<int>,"page_alpha":<int>,
 "x":<int>,"y":<int>,"w":<int>,"h":<int>,"ox":<int>,"oy":<int>,"fw":<int>,"fh":<int>,
 "rgba_sha256":"<hex>"}
```

- `page_w`, `page_h`: the decoded page size; `page_alpha`: the page's alpha number as stored (C3).
- `x` to `fh`: the eight sub-texture numbers in file order (C4).
- `rgba_sha256`: SHA-256 (lower-case hex) of the sub-texture's decoded pixels (D2, D3): for each row from top to
  bottom, `w` pixels of four bytes R, G, B, A, rows concatenated with nothing between them.

Lines are keyed by (`pack`, `name`); every field compares exactly.

## Deferrals

None. Mod packs and version 0 packs (C2, C5) have no stock instance and are not covered.

## Known weaknesses

- No game measurement: if the game's own decoder differed from the PNG standard, both sides here would agree and
  still be wrong. The pixel step the game adds when uploading (D4) is not covered.
- Name collisions across packs (C8) are listed per pack; which one a lookup returns is open.
