# Harness xml_inherit

Exact-tier harness for the XML inheritance of the animation set and action group readers (`crates/libs/data-characters/src/animsets/`; spec
`spec/data/anim-sets.md` X1 to X5; ledger rows `data.animsets.format.001`, `data.actiongroups.format.001`). It starts no game
server.

## What is compared

- **Against the reference tool** `tools/oracle/pzxml_inherit.py` (the spec's rules as code, checked by experiment E55): every XML
  file of the install's `media/AnimSets` (2973 files) and `media/actiongroups` (3258), the four street files of E55, and 1537
  invented files (`make_cases.py`: 600 random chains of up to four files with include, extend or both, random names, positions,
  text-only, blank and empty elements and padded or `./` file names; 17 broken ones: rings, self references, missing, empty
  and malformed files). The resolved tree must be equal: tags, attributes in order, the text of elements without children, the
  children. A file the reference cannot resolve must be an error in the engine too (1 stock anim set file: `base.xml` is empty).
  Names are matched ignoring ASCII case in both (27 shipped files under `animsets/player-vehicle/actions/` write `x_extends="loadHandgun.xml"`
  for `LoadHandgun.xml`; 2026-11-17: the reference learned it, the engine had it; question in `spec/QUESTIONS.md`).
- **Against the stock server** (E55, run `20261104T042833Z-9ad198`): the five Nav zones the server made from `streets.xml` equal the
  streets the engine resolves, by the rule of spec map-extras N2.

```
engine:    python3 tools/parity/xml_inherit/make_cases.py && cargo run -p pz-data-characters --release --example data_characters_probe -- xml-inherit --cases .local/engine/xml_inherit_cases
compare:   python3 tools/parity/xml_inherit/compare.py [--engine FILE] [--show N]
check:     python3 tools/parity/xml_inherit/compare.py --self-test
runner:    python3 tools/parity.py run xml_inherit
```

## Engine output format

JSON lines `{"tree":..,"file":..,"root":[tag,[[name,value]..],text,[children]]}` or `{"tree":..,"file":..,"error":"missing|unreadable|cycle"}`.

## Deferrals and tolerances

None.

## Known weaknesses

- The reference tool is the spec as code; the oracle itself (E55) shows only the street case. The file id form of `x_include`
  and `x_extends` (X1), the text-only rule (X5) and the error behaviour are source only, and the file id form is not compared (the
  reference has none; it is unit-tested).
- An element key named `node_N` finds an unnamed element at position N (the reference tool's key text); the spec says a
  parent element without a name is never found by name. The generator makes such names on purpose, so the harness follows the
  reference; the question is in `spec/QUESTIONS.md`.
