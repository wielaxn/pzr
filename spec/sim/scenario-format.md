# Sim scenario format: one scenario for the oracle and for our engine

Ledger id: sim.scenario.format.001          Tier: exact (a format)
Pinned build: 42.22 (`research-lock.json`)
Provenance: `spec/PROVENANCE.md`, entry "spec/sim/scenario-format.md". Companion of [oracle-capabilities](oracle-capabilities.md)
(what the oracle can do) and `docs/dev/tool-formats.md` (shared number and file rules, scripted input, world snapshot).

## Behaviour

A sim case is a list of steps. Every step is a call of the game's Lua API (a method on a named object, a global function or a
static function) or one of a few control steps (clock, multiplier, repeat). Because the steps are API calls, the same case is
run by a small Lua runner on the stock server and, once the Lua binding exists, by the same runner on our engine; a Rust test
harness may also run the steps natively but must produce the same reads. The result of a case is the list of values read.

## File layout

- Cases: `tests/sim/cases/<area>/<file>.jsonl`, committed. **One scenario per line** (a line is a scenario file in the sense of
  `docs/parity/sim-coverage.md`: the unit of the catalogue, runnable alone). A file holds the cases of one rule or one family
  of boundaries. Lines starting with `#` are comments. Cases are written by a small script next to the area's checker when many
  differ only in a number (`tests/sim/gen_<area>.py`), and the generated file is committed with it.
- Expected results: not committed (golden output): `.local/golden/sim/<run name>/<run id>/out.jsonl`, written by
  `tools/oracle/sim.py`, one `pzr-sim-result/1` line per case. Our engine writes the same lines to `.local/engine/sim/`.
- Checkers: `tests/oracle/sim/check_<area>.py` read the cases and a golden run and test the spec's rules (a model written from
  the spec). They are the evidence that a spec rule reproduces the oracle; the Rust harness later replaces the model with the engine.

## Scenario line (`pzr-sim-scenario/1`)

```json
{"format":"pzr-sim-scenario/1","id":"items.capacity.bag.001","area":"items","rule":"C4","tier":"exact","note":"free text",
 "setup":{"time":{"nights":3,"hour":13.5},"multiplier":4.5,"minutes_per_day":90,"sandbox":{"StatsDecrease":3},
          "rng":{"mode":"fixed","values":[0,7,3]}},
 "repeat":1,
 "steps":[
   {"op":"call","on":"@ItemContainer","fn":"new","as":"box"},
   {"op":"call","on":"box","fn":"setCapacity","args":[10]},
   {"op":"call","on":"@","fn":"instanceItem","args":["Base.Axe"],"as":"axe"},
   {"op":"call","on":"box","fn":"hasRoomFor","args":[{"ref":"player"},{"ref":"axe"}],"read":true}]}
```

| Key | Meaning |
|---|---|
| `format` | Always `pzr-sim-scenario/1`. A reader refuses another number |
| `id` | Unique, dotted: `<area>.<rule family>.<case>`. The result carries it |
| `area`, `rule`, `tier`, `note` | Catalogue fields: area (`items`, `body`, `skills`, ...), the rule label of the spec the case checks (for example `C4`), `exact` or `statistical`, free text. Not read by the runner |
| `setup.time` | `{nights, hour}`: the world clock before the first step. Defaults 0 and 9.0. World age in hours = 24 nights + hour - 7 (hour at or after 7) or + hour + 17 |
| `setup.multiplier` | The raw per-update multiplier (`getMultiplier()`), made exact whatever the server's smoothing is (oracle-capabilities O8). Default: the server's current value, which varies, so any case whose reads depend on a rate must set it |
| `setup.minutes_per_day` | Length of a game day in real minutes (default: the server's, 90) |
| `setup.sandbox` | `{OptionName: value}`: sandbox options, set before the steps and put back before the next case |
| `setup.rng` | `{"mode":"fixed","values":[...]}`: the Lua random functions return these values in turn, wrapping (reduced into the asked range: `ZombRand(n)` gives `v mod n`, `ZombRand(a,b)` gives `a + v mod (b - a)`, `ZombRandFloat(a,b)` gives `a + (b - a) v` with `v` read as a fraction). Absent: free random (statistical cases) |
| `repeat` | Statistical cases: how many times the runner repeats the whole case with free random; the result `reads` is then a list of read lists. Default 1 |
| `steps` | The steps, in order |

### Steps

| `op` | Keys | Meaning |
|---|---|---|
| `call` | `on`, `fn`, `args`, `as`, `read` | Call. `on` is a name (method call on that object), `"@Class"` (static or table function `Class.fn(...)`), or `"@"` / absent (global function `fn(...)`). `args` is a list of literals and argument objects (below). `as` saves the return value under a name. `read: true` appends the return value to the case's `reads` |
| `set_clock` | `time` | `{nights, hour}` again, mid-case |
| `set_multiplier` | `m` | Raw per-update multiplier again |
| `set_table` | `table`, `key`, `value` or `returns` | Assign `value` to `table[key]` of a global Lua table (a mod's way of tuning a constant, [tunable-constants](tunable-constants.md)); with `returns` (true or false) a function returning that boolean is assigned. Every key a case touched is put back before the next case |
| `scale_table` | `table`, `key`, `factor` | Multiply the number at `table[key]` by `factor` |
| `read_table` | `table`, `key` | Append the value at `table[key]` to the case's `reads` (what the Lua side shows) |
| `repeat` | `n`, `steps` | The inner steps `n` times (an update loop: `[{"op":"call","on":"player","fn":"update"}]` 100 times) |

Argument objects: `{"ref":"name"}` a saved object; `{"enum":"CharacterStat.HUNGER"}` a Lua enum-like value
(`Class.MEMBER`); `{"null":true}` an explicit nil. Plain numbers, strings and booleans are literals.

**Names that exist before step 1**: `player` (the scenario player, empty inventory, nothing worn, no traits, stats at start
values), `inventory` (its inventory container). Nothing else; everything else the case makes.

**Reads** are numbers, booleans, strings or nil (a read of an object other than these is its text and means nothing: read a
field of it instead). Order is the order of the `read` steps. Numbers: widened 32-bit floats keep all digits (17 significant
digits in the file); a comparator reads both sides as `f64` and, for values the game holds as 32-bit floats, compares the
`f32` rounding of both unless the case sets `tol` (a line key `tol`, absolute, default 0 for `exact`).

## Result line (`pzr-sim-result/1`)

```json
{"format":"pzr-sim-result/1","producer":"stock","id":"items.capacity.bag.001","ok":true,"reads":[10,3,true]}
```

`ok` is false when a step raised an error; `error` then holds the message and `reads` holds what was read before it. A case
that is meant to fail says so in its checker's expectation (`expect_error`), never by hiding the error. `producer` is `stock`
or `pzr`. A run file has, besides case lines, a `start`, a `ready` (the world was loaded: stock only), a `summary` and an `end`
line; comparators read only `pzr-sim-result/1` lines.

## Comparison

`exact`: equal after the number rule above, bool and string equal, error presence equal (not the message). `statistical`: the
reads of the repeats are counted per outcome (or binned for numbers) and tested against the other side at 5 sigma, with
`repeat` chosen so that a one percent shift of a probability is detected (`repeat` of at least 40,000 for p = 0.5, per the
usual normal approximation; the checker states the number it used).

## How this fits the other formats

- Number formatting, versioning and the `format` key follow `docs/dev/tool-formats.md` section 0.
- Container and item contents, when a case wants a whole-state read, use the snapshot shapes of tool-formats section 3.2:
  container `{type, cap, items}` and item `{full, cond}`. The runner has no op for it yet (reads are scalars); a `snapshot`
  read is added when a case needs it.
- A case that needs the player to walk or stand somewhere first would point to a scripted-input file (`pzr-input/1`, bot ops
  allowed) in an `input` key that the stock driver runs on the bot before step 1. Reserved: not implemented, no case uses it.

## Harness

`tools/oracle/sim.py --cases FILE --id NAME --bot`; checkers `tests/oracle/sim/check_*.py`; harness definitions
`tests/sim/harness/*.toml` (not yet wired into `tools/parity.py`: they wait for the engine's Lua binding).
