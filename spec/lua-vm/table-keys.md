# Table keys: zero, negative zero, NaN, nil, number forms, and the order of `pairs`

Ledger ids: lua.vm.table.keys.001, lua.vm.table.negzero.001, lua.vm.table.order.001          Tier: exact
Pinned build: 42.22 (research-lock.json)
Provenance: spec/PROVENANCE.md, entry "spec/lua-vm/table-keys.md"

## Behaviour

A Lua table in the game takes any value as a key, including NaN and negative zero, with the equality of Java's boxed double
(`Double.equals`) for numbers, and `pairs` gives the keys in the order they were first stored. This spec fixes the key rules that
differ from stock Lua 5.1.

## Inputs

Keys written with `t[k] = v`, `rawset`, constructors `{[k] = v}`, read with `t[k]` and `rawget`.

## Outputs

Which keys exist, what a read returns, how many entries `pairs` visits and in which order.

## Rules

Measured by probes `k01_keys` (56 cases, tests/oracle/lua_vm/probes/k01_keys.lua) and `k02_negzero` (21 value probes and 20 key cases).
Expected tables: [expected/table-keys.tsv](expected/table-keys.tsv).

- K1. Negative zero exists only as a compile-time constant. The literals `-0` and `-0.0`, a constant expression such as `0 * -1` or `-1 % 1`,
  and a value copied from them (function argument, table field, upvalue, local) are -0: `1 / v` is -inf, `string.format("%g", v)` is `-0`,
  `string.format("%.1f", v)` is `-0.0`. Nothing computed at run time makes a -0: with `z = 0`, `z * -1`, `-z`, `0 / -1`, `z / -1`, `nzc + 0`,
  `nzc * 1`, `nzc - 0`, `0 - nzc`, `-nzc`, `math.abs`, `math.floor`, `math.ceil`, `math.sqrt(-z)`, `math.atan(-z)`, `math.fmod(-1, 1)`,
  `tonumber("-0")` and `tonumber(tostring(-0))` all give +0 (`1/v` is +inf). `math.max(nzc, 0)` and `math.min(nzc, 0)` return the -0 itself.
  `tostring`, `..`, `%s`, `%d` and `table.concat` print -0 as `0` (21 value cases).
- K2. `0 == -0` is true, `rawequal(0, -0)` is true, `-0 < 0` is false, `-0 <= 0` and `-0 >= 0` are true, `1 / -0 < 0` is true.
- K3. As table keys, +0 and -0 are different keys. `t[0] = "zero"` then `t[-0]` (or a variable holding the constant -0) is nil; `t[-0] = "b"`
  then `t[0]` is nil; a table with both has two entries (`pairs` shows keys +0 and -0 in insertion order: `1/k` is inf then -inf), also in
  constructors `{[0] = "a", [-0] = "b"}` (2 entries) and with `rawset`/`rawget`. A zero computed at run time is +0 and finds the +0 key.
  `t[-0]` on an array (`{"x", "y"}`) is nil, as is `t[0]`. This is the rule the 6.1d probe `t[0] = "z"; return t[-0]` showed.
- K4. NaN is an ordinary key: `t[0/0] = 1` stores it, `t[0/0]` reads it back (every NaN is the same key, whatever its sign: `t[nan] = 1; t[-nan] = 2` is one
  entry with value 2), `rawset`/`rawget` and constructors `{[nan] = 1}` do the same, and `pairs` visits it. (Stock Lua raises an error.)
  Reading `t[0/0]` on a table without it gives nil.
- K5. `nil` as a key: `t[nil] = 1`, `rawset(t, nil, 1)` and `{[nil] = 1}` are accepted and store nothing (no error, `t[nil]` is nil and `pairs`
  does not show it). Reading `t[nil]` gives nil.
- K6. Numbers are keys by their exact double value, with no integer/float distinction: `t[1]` and `t[1.0]` are the same key (`#t` is 1 after
  `t[1] = "a"; t[1.0] = "b"`); `t[2^53]` and `t[2^53 + 1]` are the same key (the sum rounds back to 2^53), `t[2^63]` and `t[2^64]` are
  different; `t[0.1 + 0.2]` is not `t[0.3]`; `t[1/3]` is `t[0.3333333333333333]` and not `t[0.33333333333333337]`; `t[1/0]` is `t[math.huge]`
  and `t[-1/0]` is `t[-math.huge]`; `t[1e300]` and `t[1e-300]` are ordinary keys. `t["1"]` and `t[1]` are different keys; `t[10]` is `t[5 + 5]`
  and `t["10"]` is `t["1" .. "0"]`. Booleans, tables and functions are keys by identity/value (`t[true]`, `t[false]`, two different tables).
- K7. `pairs` visits keys in the order they were first stored (the 6.1d order rule, re-measured here in 15 more cases): keys assigned 3, 1, 2 come
  back 3, 1, 2; 10 down to 1 comes back 10 down to 1 (and `#t` is 10); mixed keys `x, 1, 0.5, -1, a, 1.5, 2` come back in that order; `t[1.0]`
  then `t[2]` then `t[1] = "c"` gives `1=c, 2=b` (overwriting keeps the place); deleting a key (`t.a = nil`) and storing it again moves it to the
  end (`b, c, a`); a constructor `{10, 20, x = 1, 30, y = 2}` gives `x, y, 1, 2, 3` (named keys before the positional ones, in text order);
  float keys `0.3, 0.1, 0.2` come back as stored (not sorted); 7 string keys come back as stored; 100 integer keys stored 100 down to 1 come
  back 100 down to 1; negative and positive integers `-1, 1, -2, 2` come back as stored. `#t` after `t[2]=, t[4]=, t[1]=, t[3]=` is 4.
- K8. Assigning nil to every visited key inside a `pairs` loop is safe and visits all keys (`{1,2,3,4}` visits 1,2,3,4 and ends empty). Adding a
  key inside a `pairs` loop ends the loop at its next step without an error (one body run in the probe).
- K9. `ipairs` stops at the first nil (`{1, 2, nil, 4}` gives 2 steps) and treats `t[1.0]`, `t[2.0]` as `t[1]`, `t[2]` (2 steps, `#t` is 2).

## Quirks

K1 to K5 differ from stock Lua 5.1 (-0 has no run-time existence, NaN and nil keys do not raise). Registry rows `Q100` (NaN key accepted), `Q101`
(`-0` and `0` are two keys).

## Ranges and edge cases

NaN keys and -0 keys count as keys for `next`/`pairs` like any other. Not measured: the table length `#t` with a -0 key (`#t` is unaffected, 2 for
`{1, 2}` with `t[0]` and `t[-0]` set), more than 2 zero forms (there are only two).

## Randomness

None.

## Lua-visible API

Plain table syntax, `rawget`, `rawset`, `pairs`, `ipairs`, `next` is absent (see the boot-globals spec).

## Harness

`python3 tests/oracle/lua_vm/run.py k01_keys` and `... k02_negzero`; expected lines in `expected/table-keys.tsv`.
