# Harness data_translations

Exact-tier harness for the translation tables and lookups (ledger row `data.translations.001`, spec
`spec/data/translations.md`): the language list and choice, the 30 tables with the merge rule, mod translation files,
`getText`/`getTextOrNull` with argument formatting, the named lookups (items, recipes, groups, moveables, evolved
recipes, the small tables), the translator credits, and the 22 malformed file forms.

```
engine:  cargo run -p pz-data-text --release --example data_text_probe -- translations   (.local/engine/data_translations.jsonl)
compare: python3 tools/parity/data_translations/compare.py [--only ID,ID] [--show N]
check:   python3 tools/parity/data_translations/compare.py --self-test
queries: python3 tools/parity/data_translations/gen_queries.py   (rewrites queries/*.tsv from the oracle probes)
runner:  python3 tools/parity.py run data_translations
```

## Cases

`cases.tsv`: `id`, `kind`, mods (repository-relative folders of the invented mods under `tests/oracle/translations/mods`,
in the order the oracle ran them), input, golden run.

| Kind | What the engine does | Compared with |
|---|---|---|
| `lang_dump` | Replays an oracle language dump: for each `LANG` line selects the language, for each `K` line asks the lookup the dump asked (`getTextOrNull` for the text tables; item, recipe, group, moveable, evolved names) | the dump's `LANG` and `K` lines, line for line: 98,965 lookups in FR, RO, UA, STREW, TH, CA, EN |
| `script` | Runs a query script (`queries/*.tsv`: label, op, format, arguments) against a session that starts in the server's state (no mods active, English) and changes language, reloads and activates the mods as the oracle probe did | the probe's output lines, matched by label in order |

Scripts: `t3` (mod override order, before and after a reload, three languages, every named lookup), `t3b` (argument
formatting, the failure fallback, missing keys, language choice), `t6` (credits, moveable names, item names, language
objects), and `t5` once per malformed form (22 runs): which texts are loaded after the failure, which tables stay empty.
The Java library's error message of a failed load is not compared (the oracle's Lua sees `ok`).

## Weaknesses

- Map and mod texts (`getMapInfo`, `getModInfoByID`, spec T4, rule P1/M5) and `PerkFactory.getPerkName` are not in the
  harness; the engine has no map-information or mod-information record to attach them to yet.
- Item display names that fall back to an item script use the tables as they were at start, which is what the script
  reader will hold (spec N1); the harness does not load the item scripts.
- The format language is the part Java's formatter shares with `%s`, `%S`, `%b`, `%h`, `%n`, `%%` and argument positions;
  conversions that need numbers always fail for text arguments, which every argument is (spec X2).
