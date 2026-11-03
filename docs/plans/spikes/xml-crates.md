# Spike: XML crates against the in-house reader

Role: implementer, Track C (only the install's XML read as data; no game source or Lua read). Date: 2026-11-03.
Decision rule from the owner: a crate is approved only for a measured speed difference or for fixing a robustness
gap in `crates/data/src/xml.rs`.

## Verdict

Keep the in-house reader. Parsing every XML file the engine reads (6231 files, 3.03 MB) into `Element` trees takes
about 8 ms with the in-house reader; the fastest candidate (quick-xml) is 14 percent slower with an adapter that
builds the same trees, and no candidate gets near the 1.5x bar. Whole-set time is 8 ms in absolute terms, once per
start-up. All four give equal trees on every install file. The one robustness gap found (a stack overflow on
hostile nesting, and quadratic time on a long run of ampersands) is fixed in the in-house reader in a few lines,
so no crate is needed for it either. The three crates stay as dev-dependencies of `pz-data` for the benchmark only.

## What the engine reads

Only `media/AnimSets` and `media/actiongroups` go through `xml.rs` today (`animsets.rs`): 2973 + 3258 = 6231
`.xml` files, 3.03 MB (2.37 MB and 0.66 MB). Facts about them (shell checks on the oracle install copy
`.local/oracle-install`): 46 files use CRLF line ends, none has a byte order mark, a DOCTYPE, a namespace
declaration, an `&` of any kind (no entity or character reference appears at all) or a non-ASCII byte; one file is
empty (`AnimSets/base.xml`, rejected by all four). The other 1870 XML files under `media` (items, clothing,
decals, maps, radio, ...) are not read yet; they were used for the equality check only.

## Method

`crates/data/examples/xml_bench/` (`main.rs`, `adapters.rs`, `checks.rs`); the candidates are dev-dependencies only:
quick-xml 0.42.0 (MIT), roxmltree 0.21.2 (MIT OR Apache-2.0), xmlparser 0.13.6 (MIT OR Apache-2.0). Each adapter
produces the in-house `Element` (tag, attributes in order, children, text joined, entities decoded; comments,
declaration, processing instructions skipped; end tags checked; text outside the root ignored). roxmltree is given
`allow_dtd`. xmlparser does not decode entities, so its adapter uses a copy of the in-house decoder.

    taskset -c 20 target/release/examples/xml_bench .local/oracle-install bench   # also: equal, cases, fuzz, deep, slow

Release profile (thin LTO, codegen-units 1), single thread, files read into memory first (the timing is parsing
and tree building plus dropping the tree, no disk), one warm-up pass, then 7 repetitions of 5 passes with the four
readers interleaved. Machine: Ryzen 9 9950X3D, 32 logical cores. Other agents were running (load average 10.2 to
12.5, their processes at nice 19), so the run is pinned to logical core 20 (5 percent busy in a 3 s sample before
the run; sibling thread 4 not checked). The spread between repetitions is small (below), and two more runs on cores
5 and 1 gave the same ordering within 0.1 ms.

## Speed (ms for the whole set, one pass)

| Reader | median | min | max | MB/s | vs in-house |
|---|---|---|---|---|---|
| in-house | 8.04 | 8.00 | 8.77 | 377 | 1.00x |
| quick-xml (adapter) | 9.33 | 9.24 | 9.42 | 325 | 0.86x (slower) |
| xmlparser (adapter) | 9.47 | 9.42 | 9.56 | 320 | 0.85x |
| roxmltree (adapter) | 12.12 | 11.99 | 12.96 | 250 | 0.66x |

The crate alone, without building an `Element` tree (quick-xml events counted, roxmltree's own DOM, xmlparser tokens
counted; first run): quick-xml 4.45 ms, xmlparser 4.35 ms, roxmltree 8.33 ms. So the tokenisers are about twice as
fast as the in-house reader's whole job, but building owned strings and child vectors costs as much again, and that
cost is the same for every reader because the engine's `Element` is owned. Even a zero-cost tokeniser would save
under 4 ms once per start-up.

## Equality on the install files

Command `equal`. Engine files (6231): quick-xml and roxmltree give identical trees on 6184 and on 46 more after the
XML standard's line-end and attribute white-space folding (below), 0 differences, 1 file rejected by both and by the
in-house reader (the empty `base.xml`), 0 accept/reject disagreements. xmlparser: identical on 6230, 1 rejected by
all. Other `media` XML (1870 files, not read by the engine yet): the same, 0 differences and 0 disagreements for all
three (1844 need the folding because they use CRLF).

## Where the readers differ (command `cases`, 22 hand-made inputs)

- Line ends and attribute white space: quick-xml and roxmltree follow the standard (CRLF becomes LF in text, tab and
  line breaks in attribute values become spaces); the in-house reader and xmlparser keep the bytes as written. This is
  the only difference on install files (46 CRLF files). `animsets.rs` trims text and does not compare attribute white
  space, so nothing depends on it; if it ever matters, folding is a few lines in the in-house reader.
- Unknown entity (`&nbsp;`), lone `&`, bad character reference (`&#0;`, `&#xD800;`): the in-house reader and xmlparser
  (with the same decoder) keep the text as written; quick-xml errors on a lone `&` and on a bad reference; roxmltree
  errors on all three. The strict behaviour is what the standard says, and the install has none of them. Mods might.
- Leniency of the in-house reader (shared with xmlparser or quick-xml in places): accepts duplicate attributes
  (quick-xml and roxmltree reject), `<` in an attribute value and names with characters the standard forbids
  (roxmltree and xmlparser reject), `]]>` or `--` in text or comments (roxmltree and xmlparser reject). quick-xml also
  accepts text before the root and junk after it (the in-house reader, roxmltree and xmlparser reject).
- DOCTYPE with an internal subset: the in-house reader errors (it skips to the first `>`); quick-xml and xmlparser
  pass the declaration by and leave `&e;` unexpanded; only roxmltree expands the declared entity. A plain DOCTYPE is
  accepted by all. No install file has one.
- Namespaces: the in-house reader, quick-xml and xmlparser keep prefixed names and `xmlns` attributes as plain
  names; roxmltree resolves them and drops the `xmlns:` declarations from the attribute list. Mod XML with
  namespaces is not expected; if it appears roxmltree is the one that models it.
- Byte order mark: all four accept it. Invalid UTF-8 is not a reader question: `XmlTree::read_folder` converts with
  lossy decoding before parsing, for every reader alike.

## Robustness (commands `fuzz`, `deep`, `slow`)

- Truncation: every cut point of 40 install files (16783 cuts) and 30000 random byte mutations of install files and 5000
  random strings of XML punctuation: 0 panics for all four readers; no truncated document was accepted by any.
- Deep nesting (`<a>` repeated, in a child process because a stack overflow aborts): before the fix the in-house
  reader survived 10000 levels and aborted (stack overflow) at 100000 and 1000000; quick-xml and xmlparser (with
  iterative adapters) survived 100000 and aborted at 1000000, where the recursive drop of the `Element` tree itself
  overflows; roxmltree aborted at 100000. So the gap is real but small (real files nest a dozen levels) and the crates
  do not close it for the tree type we use.
- Slow inputs: `<a>` followed by 200000 `&` and one `;`: in-house 767 ms, xmlparser adapter 630 ms (the shared
  decoder), quick-xml 0.0 ms, roxmltree 0.2 ms. 200000 sibling elements: 18 to 27 ms for all four. The in-house
  decoder searched the rest of the text for `;` after every `&`, which is quadratic.

## What changed in `crates/data/src/xml.rs`

Two constants and a few lines, after the numbers above: `MOST_NESTING_DEPTH = 512` (deeper input is an error, not a
stack overflow; the depth of real files is a dozen) and `MOST_REFERENCE_BYTES = 16` (an ampersand looks for its `;`
only within that distance; the output is the same as before). After the change: 100000-level nesting is an error
for in-house at every depth tried, the 200000-ampersand input takes 1.4 ms, whole-set parse is unchanged (8.0 to
8.1 ms), and equality with the three crates is unchanged. Two unit tests were added (`hostile_nesting_...`,
`a_run_of_ampersands_...`). The `Element` API and `animsets.rs` are untouched.

## When to reopen

If mod XML needs namespaces, internal DTD entities or strict standard-conforming errors (roxmltree is the fit and
costs 4 ms over the engine's files), or if a later phase reads the large map and clothing XML on a hot path (then
measure those files with this benchmark first; the other 1870 files can be added to the timed set in one line).
