# The math library: which double each function returns

Ledger ids: lua.vm.math.results.001, lua.vm.math.fmod.001, lua.vm.math.ldexp.001, lua.vm.math.members.001          Tier: exact
Pinned build: 42.22 (research-lock.json)
Provenance: spec/PROVENANCE.md, entry "spec/lua-vm/math-functions.md"

## Behaviour

`math.sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`, `exp`, `log`, `log10`, `sqrt`, `pow`, `deg`, `rad`,
`floor`, `ceil`, `fmod`, `ldexp` and the operator `^` return doubles. For the transcendental functions the last bits matter: a script that
prints a result, uses it as a table key or compares it exactly sees them. This spec fixes which double each function returns.

## Inputs

One or two numbers.

## Outputs

A number (a double).

## Rules

Measured by probe `m01_math` (tests/oracle/lua_vm/probes/m01_math.lua, run on the stock server; 58 inputs per one-argument function, 16
for `asin`/`acos`, 74 for `atan`, 180 argument pairs for each two-argument function, 180 for `^`). The inputs include 1, 2, 0.5, 10,
1e-5, 1e5, e, pi, negatives, 1e10, 1e15, 1e22, 1e-10, fractions of pi, 0.999999, 1.000001, 6.02e23. Each result was read back with `tostring`
(shortest round-trip digits, so the double is known exactly) and compared with the same function of the JRE that ships in the oracle
install (Java 25), run by `tests/oracle/lua_vm/java/Ref.java` and `tests/oracle/lua_vm/mathcmp.py`, and with the C library of the
machine (Python `math`). Expected results: `spec/lua-vm/expected/math-results.tsv` (1,850 rows).

- M1. The one- and two-argument functions above return exactly the value of the JRE's fast `Math` class function, not the value of
  its `StrictMath` (fdlibm) class and not always the correctly rounded value. Agreement of the game's result with each reference:

  | function | cases | = JRE Math | = JRE StrictMath (fdlibm) | = C library |
  |---|---|---|---|---|
  | sin | 58 | 58 | 58 | 57 |
  | cos | 58 | 58 | 54 | 58 |
  | tan | 58 | 58 | 55 | 58 |
  | asin | 16 | 16 | 16 | 16 |
  | acos | 16 | 16 | 16 | 16 |
  | atan | 74 | 74 | 74 | 72 |
  | atan2 | 180 | 180 | 180 | 157 |
  | sinh | 58 | 58 | 58 | 43 |
  | cosh | 58 | 58 | 58 | 41 |
  | tanh | 58 | 58 | 56 | 58 |
  | exp | 58 | 58 | 56 | 51 |
  | log | 58 | 58 | 57 | 57 |
  | log10 | 58 | 58 | 54 | 53 |
  | sqrt | 58 | 58 | 58 | 58 |
  | pow and `^` (each) | 180 | 180 | 179 | 177 |
  | deg | 58 | 58 | 58 | 58 |
  | rad | 58 | 58 | 58 | 58 |
  | floor, ceil | 58 each | 58 | 58 | 58 |

  So an implementation that uses fdlibm for `sin cos tan exp log log10 tanh pow` or the C library for `sinh cosh exp atan2 log10 atan`
  gets wrong last digits in the percentages shown (for example 12% of `exp` inputs with the C library, 26% of `sinh`, 29% of
  `cosh`, 13% of `atan2`; 7% of `cos`, 5% of `tan` and 7% of `log10` with fdlibm). The 6.1d finding that `math.exp(1)` is the double `e`
  (2.718281828459045, digits `...452` at `%.17g`) and not fdlibm's `...455` is the same fact.
  The functions whose fdlibm and `Math` results agree on every sample (sinh, cosh, asin, acos, atan, atan2, sqrt, deg, rad, floor, ceil)
  can be done with fdlibm or the C library as long as the samples agree; the table file is the check.
- M2. Which JVM routine runs (a hardware-specific "intrinsic" routine on x86-64 Linux, in the JRE of the pinned install) is a property
  of the JRE and the CPU family, not of the game. Not observable here: the values on another CPU architecture or JRE (the oracle ran
  on x86-64 only). A Rust VM that must be bit-exact with this machine has to reproduce the x86-64 routines of that JRE; the 1,850 table
  rows give the exact expected values for a test.
- M3. `math.deg(x)` is `x * 57.29577951308232` and `math.rad(x)` is `x * 0.017453292519943295` (equal to the JRE conversions in 58 of 58
  cases each). `math.pi` is 3.141592653589793.
- M4. `math.fmod(x, y)` is `x - y * trunc(x / y)` in doubles (not the exact C `fmod`): `fmod(1, 0.1)` is 0, `fmod(1, 1e-5)` is
  9.99999999995449e-06, `fmod(3, 1e-5)` is -4.440892098500626e-16. 180 of 180 pairs equal this formula; 153 of 180 also equal the exact
  remainder (the other 27 differ in the last digits or in the sign of tiny results). `fmod(x, 0)` is NaN. The operator `%` is not this
  function (see the earlier battery: `%` has the Java sign rule).
- M5. `math.ldexp(x, e)` is `x * (1 << e)` with `e` cut to an integer first and the shift done in 32-bit integer arithmetic (shift count
  modulo 32, result a signed 32-bit integer): `ldexp(1, 0.5)` is 1, `ldexp(1, 31)` is -2147483648, `ldexp(1, -1)` is -2147483648 (shift by 31),
  `ldexp(1, -2)` is 1073741824, `ldexp(3, 32)` is 3. 180 of 180 pairs.
- M6. `math` has these members (34): abs, acos, asin, atan, atan2, ceil, clamp, cos, cosh, deg, exp, floor, fmod, frexp, huge,
  isBetweenInclusive, ldexp, length2, length2sq, log, log10, max, min, modf, pi, pow, rad, rangesOverlap, sign, sin, sinh, sqrt, tan, tanh.
  Absent: `cbrt`, `random`, `randomseed`, `mod`. (`clamp`, `sign`, `length2`, `length2sq`, `isBetweenInclusive`, `rangesOverlap` are engine additions,
  see spec/lua-api.) `frexp` and `modf` were not sampled in this step.
- M7. `math.floor` and `math.ceil` never return negative zero (`math.ceil(-0.5)` prints as 0 and `1/math.ceil(-0.5)` is +inf). Details of zero in
  [table-keys](table-keys.md), rule K1.
- M8. Argument handling (from the error matrix, [error-texts](error-texts.md)): `math.floor("3.7")` is 3 (a numeric string is accepted);
  `math.floor("x")` raises `bad argument #1 to 'floor' (double expected, got nil)`; `math.floor(nil)` raises `missing argument #1 to 'floor'`;
  `math.floor()` raises `Not enough arguments`; `math.max()` returns nothing.

## Quirks

M1 means the game's numbers depend on the JVM's routine for each function, not on a mathematical definition. Registry row `Q099`.

## Ranges and edge cases

NaN, infinities and zero follow the JRE: `log(0)` is -inf, `log(-1)` is NaN, `sqrt(-1)` is NaN (printed `nan`), `pow(0, 0)` is 1, `atan2(0, -1)` is pi.
These were in the sample (0 and negatives are in the input list); the expected file has the rows.

## Randomness

None (the game has no `math.random`).

## Lua-visible API

`math.*` as listed in M6.

## Harness

`python3 tests/oracle/lua_vm/run.py m01_math` then `python3 tests/oracle/lua_vm/mathcmp.py .local/lua_vm/m01_math.txt` (prints the table of M1).

## Implementation status

Implemented 2026-11-05 as a documented last-digit difference, not parity: the VM (patch 0045) computes `sin cos tan asin acos atan atan2 sinh cosh tanh exp log log10 pow` and `^` with fdlibm 5.3, the JRE's `StrictMath`.
Rows of `expected/math-results.tsv` that equal the game: sin 57 of 57, asin 16 of 16, acos 16 of 16, atan 62 of 62, atan2 180 of 180, sinh 57 of 57, cosh 57 of 57, cos 53 of 57, tan 54 of 57, exp 55 of 57,
log 56 of 57, log10 53 of 57, tanh 55 of 57, pow 179 of 180, `^` 179 of 180 (the `StrictMath` column of M1, in rows). `abs ceil floor sqrt deg rad` equal on every row; `fmod` and `ldexp` come from the boot shim (M4, M5).
Tests: `crates/libs/lua/tests/math_results.rs` (every row, interpreter and compiled, and folded constants) and `crates/plugins/runtime/lua/tests/math_digits.rs`.

