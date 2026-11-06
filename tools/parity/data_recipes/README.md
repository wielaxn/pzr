# Harness data_recipes

Exact-tier harness for the craft recipe scripts and the item values they fill in (ledger rows `data.recipes.*` and
`data.items.recipelists.001`; spec `spec/data/craft-recipes.md`).

## What is compared

For every craft recipe the oracle's script manager holds after boot (`getAllCraftRecipes`: craftRecipe blocks;
`getAllBuildableRecipes`: the recipes of entity scripts), the golden dump holds every value the recipe object
exposes through a zero-argument getter, with its input and output lines expanded as nested objects. For every item
it holds the six values craft recipes fill in (`getResearchableRecipes`, `getUsedInRecipes`,
`hasResearchableRecipes`, `isCraftRecipeProduct`, `isUsedInBuildRecipes`, `isUsedInRecipes`), read in that order,
items in ascending full type order (the order matters for linked items, spec U6). The engine side parses the same
install's `media/scripts` and must produce the same lines.

```
oracle:  python3 tools/oracle/run.py --scenario recipes_dump      (twice; the two runs must be identical)
engine:  cargo run -p pz-content --release --example content_probe -- recipes [--mod ID=MOD_FOLDER ...]   (writes .local/engine/recipes_dump.jsonl)
compare: python3 tools/parity/data_recipes/compare.py [--props @list] [--ignore a,b] [--show N] [--json OUT]
check:   python3 tools/parity/data_recipes/compare.py --self-test
runner:  python3 tools/parity.py run data_recipes   (the [runner] table in scenario.toml)
```

Exit status 0 only when there is no difference. Golden runs: `.local/golden/recipes_dump/20261103T140006Z-f073b0`
and `20261103T140039Z-0c6855` (identical). The six item values also equal those of golden `items_dump` for all
5092 items, so a pass here closes the six recipe-list deferrals of `data_items`.

## Engine output format (what the engine probe writes)

JSON lines, UTF-8. Order does not matter; other lines are ignored.

```
{"kind":"recipe","source":"craftRecipe"|"entity","full":"<Module>.<Name>","name":"<Name>","order":<n>,
 "props":{"<getter name>":<encoded value>, ...},"extra":{"<field>":<encoded value>, ...}}
{"kind":"item","full":"<Module>.<Name>","props":{"<getter name>":<encoded value>, ...}}
```

A recipe line is keyed by `source` and `full`; `name` and `order` are informative (the position in the manager's
list, spec O2 and O3) and are not compared. `extra` fields are compared as properties named `extra:<field>`:

| Field | Value |
|---|---|
| `xpAward`, `skillRequired`, `autoLearnAny`, `autoLearnAll` | list of `"<perk id>:<level>"` texts, one per element (spec R6) |
| `ioLines` | list of `"input:<line>"` / `"output:<line>"` texts, every line in reading order (spec R8) |
| `debugText` | deferred (not compared) |

Encoded values are those of `data_items` (a property whose value is null is left out):

| Encoding | Meaning |
|---|---|
| `"b:true"`, `"b:false"` | boolean |
| `"n:<text>"` | number; any text that parses to the same 64-bit float |
| `"s:<text>"` | string, exact |
| `"o:<text>"` | opaque object by its text, exact. References to other script objects are by name: `o:Item:<full type>`, `o:Fluid:<name>`, `o:Energy:<name>`, `o:ItemTag:<namespace>:<name>`, `o:Perk:<id>`, `o:Script:<full type>` (timed action), `o:CraftRecipe:<name>`; enumerations by their name (`o:Item` resource type, `o:Keep` mode, `o:Exact` fluid mode, `o:OpenBox` group); other objects by a fixed text with `@ADDR` in place of an address (copy it from the golden) |
| `[ ... ]` | ordered list of encoded values |
| `{"set":[ ... ]}` | unordered collection; elements compare as a multiset |
| `{"class":"<name>","props":{...}}` | nested object with its own readable values. Recipes nest two levels: an input or output line (level 1), then its mapper or attached line (level 2); deeper objects are opaque. The class text is fixed per kind of object (copy it from the golden) |

Which getters exist, and which need arguments and are therefore not dumped, is in the golden `meta` line
(`classes`: one entry per object kind with `readable` and `needs_args`).

## Tolerances

None. Numbers compare as 64-bit floats (values read as 32-bit floats must be widened, as in `data_items`).

## Deferrals (proposed by the spec writer, accepted by the owner 2026-11-03)

`scenario.toml` lists them; every run prints them with the number of top-level golden values each skipped.

- `getTranslationName` on entity recipe lines only: comes from the UI skin scripts, which no spec covers yet.
- `getInputFluidFilterDisplayName`, `getInputFluidFilterTooltip`, at every nesting level: translated fluid names.
- `extra:debugText`: a debug text, not recipe behaviour.

`[[compare.deferred]]` entries take `property`, `reason`, `closes_in`, and optionally `applies_to` (a line key
prefix such as `recipe:entity`) and `nested = true` (also remove the property inside nested objects).
`[[compare.known_differences]]` entries take `line` (a line key such as `item:Base.Axe` or
`recipe:craftRecipe:Base.MakeRope`), `property`, `reason`, `closes_in`; a listed difference that disappears fails
the run until it is removed.

## Known weaknesses

- The golden is one build and the stock scripts only. Mod cases (merging, removal, linking failures, linked items,
  module order) are checked against the explore runs of experiments E16 and E17 (`tests/oracle/craft_recipes/`),
  not by this harness.
- Linking failures stop the oracle's world from loading, so they cannot be dumped; the spec records the measured
  outcome.
- The order of several tags in one input uses measured tag hash values (`spec/data/item-tag-hashes.tsv`); they are
  a property of the build's runtime.
- Item values that depend on read order (spec U6) are compared for the dump's read order only.
