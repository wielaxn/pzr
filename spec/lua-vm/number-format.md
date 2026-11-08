# `string.format` of numbers: the digits of `%f`, `%g` and `%e`

Ledger ids: lua.vm.format.fixed.001, lua.vm.format.general.001, lua.vm.format.scientific.001          Tier: exact
Pinned build: 42.22 (research-lock.json)
Provenance: spec/PROVENANCE.md, entry "spec/lua-vm/number-format.md" (class E read: yes, see there; confirmed by the oracle on 6,532 strings)

## Behaviour

`string.format("%.Nf", x)`, `%g` and `%e` do not print the exact decimal expansion of the double, as C does. They compute the digits with double-precision
arithmetic in a fixed order of operations, so the last digits of a long format are the rounding noise of that arithmetic. With 15 digits or fewer the result is the
ordinary correctly rounded text with ties to even; with 16 and 17 significant digits (the `%.16g`, `%.17g`, `%.17f` forms a script uses to see a double's digits) the text differs from C in
a way an exact implementation must reproduce. This closes the 6.1d findings: `%.17g` of `math.sin(1)` is `0.84147098480789650`, of `math.pi` is
`3.1415926535897931`; `%.16g` of `math.sin(1)` is `0.8414709848078966` (C gives `...965`).

## Inputs

A double, a precision `N` (default 6; `%g` treats 0 as 1) and the conversion letter.

## Outputs

A string.

## Rules

Measured by probe `m01_math`: the result of 21 math functions at 1,633 inputs, each formatted with `%.17g`, `%.15g`, `%.16g` and `%.17f` (6,532 strings; the inputs with magnitude below
1e-12 or above 1e25 were left out, see F9), and by probe `n01_format` (368 more strings: `%e %.0e %.3e %.10e %E %.2E %g %.3g %.10g %G %.2G %f %.0f %.3f %.1f %.20f` of 23 values, 368 of 368 equal the model, 1 error case included). Every string equals the output of the model `tests/oracle/lua_vm/numfmt_model.py` (6,531 strings equal, and the one
`%.17f` of 1.0506882097005864e+22 raised an error in the game and in the model). The model is the executable form of rules F1 to F8 and the check is
`python3 tests/oracle/lua_vm/numfmt_model.py .local/lua_vm/m01_math.txt`. Expected strings: [expected/number-format.tsv](expected/number-format.tsv).

All arithmetic is IEEE double. "Round" means: round to the nearest integral value, a tie going to the even neighbour, computed as `floor(x + 0.5)` and then corrected
down by one when `x + 0.5` is integral and odd; a negative value is rounded as the negative of the rounding of its absolute value.

- F1. Sign: a negative number (including negative zero) prints `-` and is formatted as its absolute value; `inf`, `-inf`, `nan` print those words; `+` and space flags add `+` or space before a non-negative number.
- F2. `round_decimals(x, p)`: multiply `x` by 10^p (10^p is computed as a signed 64-bit integer power and then turned into a double: exact up to p = 18, wrapping around for p >= 19 (10^19 is negative, 10^20 is 7766279631452241920), which is why `%.20f` of 0.1 reads `0.10000000000000000000` but `%.20f` of 100000 reads `100000.00000000000000000000`), Round, divide by 10^p. `round_significant(x, p)` (x > 0): find the power of ten that makes `x` fall in
  [10^(p-1), 10^p) by multiplying or dividing a multiplier by 10 step by step, Round `x * multiplier`, divide by the multiplier; zero stays zero.
- F3. `%.Pf` (fixed): `v = round_decimals(x, P)`; integer part `i = floor(v)`, fraction `f = v - i`; multiply `f` by 10, P times (one multiplication each time, not one multiplication by 10^P);
  `f = Round(i + f) - i`. Print `i` in decimal digits (at least one), a point if `P > 0`, then `f` as a decimal integer padded on the left with zeros to P digits.
- F4. Printing a double as an integer: the digits come from the repeated operation `d = floor(value / 10)`, digit `value - d * 10` (double arithmetic), `value = d`, least significant first. For values up to
  2^53 this is exact. Above 2^53 the quotient rounds, so the last digits are not the digits of the double: `%.17f` of 0.8414709848078965 prints the fraction digits `84147098480789650`, not `...648`. If the
  digit computed this way is outside 0 to 9 (it happens for integer parts of about 1e22 and more) the call raises an error (Java index exception) instead of printing.
- F5. `%.Pg`: `P` is at least 1. `x = round_significant(abs, P)`. If `x` is 0, or `1e-4 <= x < 10^P`, print in fixed style: `size` is 1 for zero, 0 when `floor(x)` is 0, otherwise the count of integer digits found by dividing a copy by 10
  while it is at least 10; print the integer part (F4), then the fraction with `P - size` significant digits by rule F6 with trailing zeros removed (and the point removed when nothing is left). Otherwise print in scientific style (F7)
  with `P - 1`. So `%g` has no trailing zeros: `%.17g` of 0.5 is `0.5`, of 1 is `1`, of `math.sin(0.75)` is `0.681638760023334` (shorter than 17 digits where the arithmetic produced zeros).
- F6. Significant fraction digits of `y` with `sd` digits: `i = floor(y)`; `f = round_significant(y - i, sd)`; multiply `f` by 10, `sd` times, counting in `lead` the steps after which `floor(f)` is still 0 while `f` is not 0 (when the integer part is
  0 and `f` is not 0, every such step adds one more step to the loop); `f = Round(f)`; remove trailing zero digits from `f`; print `lead` zeros then `f` as an integer (F4).
- F7. `%e` and the scientific style of `%g`: scale `x` to [1, 10) by dividing or multiplying by 10 one step at a time, counting the exponent; apply `round_decimals(x, P)` and repeat the scaling once more (two passes); print the mantissa by F3 (for `%e`)
  or F6 (for `%g`), then `e`, the sign `+` or `-`, and the exponent with at least two digits.
- F8. The conversions `%d %i %u %x %X %o %c %s %q` follow the earlier battery rules (patch 0010 and 0013 notes); they were not re-measured here.
- F9. **A format that never returns.** `round_significant` (F2) grows its multiplier by tens until `x * multiplier` reaches 10^(P-1); for a tiny `x` the multiplier overflows to infinity before that, and the
  second loop then divides infinity by ten forever. So `string.format("%g", x)` and `%e` (and every `%g`/`%e` path) **never return** when `0 < |x| < 10^(P-1) / 1.7976931348623157e308`
  (about 5.6e-293 for 17 digits, 5.6e-304 for the default 6 digits; every denormal for any precision): the Lua thread loops, the server stops answering. Observed: the first `m01_math` run stalled on a `%.17g`
  of 1e-300 and was killed after 150 s; the model loops the same way (`tests/oracle/lua_vm/numfmt_model.py` with 1e-300 does not finish). `%f` of tiny values is fine (it returns zeros). This is a defect of the original; the
  engine must reproduce the hang only if a switch for it is wanted (owner decision, see QUESTIONS). Inputs outside 1e-12 to 1e25 were left out of the 4-format sweep for this reason and for the error in F4.
- F10. Which doubles the math functions return is [math-functions](math-functions.md); `tostring` and `..` print numbers with the shortest round-trip digits in the Java style (earlier battery), not with this arithmetic.

## Quirks

The whole of F3 to F7 is an original behaviour that differs from C (`Q105`, and `Q106` for the hang): digits beyond the 15th are arithmetic noise.

## Ranges and edge cases

Zero prints `0` for `%g` and `0.000...` for `%f`; `%.0f` prints no point; `%.20f` of 1234567.891 raises an error (index exception, F4); precision above 18 wraps the integer power (F2), confirmed on 23 `%.20f` values.

Flags and widths (probe `n01_format`, [expected/format-grid.tsv](expected/format-grid.tsv)): `%10.3f` pads on the left with spaces, `%-10.3f` on the right, `%+.2f` and `% .2f` add `+` or a space, `%010.3f` pads with zeros after the sign, `%#.0f` keeps the point (`3.`), `%#g` keeps trailing zeros (`1.00000`, `0.0500000`), `%#x` adds `0x` (`0x7b`; `%x` of -1 is `ffffffff`, 32 bits), `%d` of 2^31 is `2147483648` and of 2^32 + 5 is `4294967301` (64-bit), `%u` of -1 is `4294967295`, `%c` takes the unit value of the argument. The `%e` and `%g` rules are the same arithmetic as F5 and F7 (`%e` of 123.456 is `1.234560e+02`, `%.0e` of 0.5 is `5e-01`, `%E` upper-cases, `%G` of 1234567.891 is `1.23457E+06`).

## Randomness

None.

## Lua-visible API

`string.format`.

## Harness

`python3 tests/oracle/lua_vm/run.py m01_math` and `python3 tests/oracle/lua_vm/numfmt_model.py .local/lua_vm/m01_math.txt` (probe `n01_format` adds `%e`, `%E`, `%G`, flags and widths).

## Implementation status

Implemented 2026-11-05 (patch 0046, `lj_numfmt_ported.c`, origin ported): rules F1 to F8 for `%e %E %f %g %G` with flags, width and precision; `tostring` and `..` are unchanged (F10). Agreement with the expected strings:
`expected/number-format.tsv` 3,772 of 3,772 (the index-error row included), the 24 float rows of `expected/format-grid.tsv` 552 of 552 (the 368 of probe `n01_format` included), and all 6,532 strings of the `m01_math` run.
Differences by decision: F9 is not reproduced (the cases that never return in the original print the exact digits and return at once; tested); a digit below 0 raises the index error too (F4 reads "outside 0 to 9").
Tests: `crates/libs/lua/tests/number_format.rs`.

