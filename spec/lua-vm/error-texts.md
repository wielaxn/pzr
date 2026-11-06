# Error values and error texts of the Lua VM

Ledger ids: lua.vm.errors.text.001, lua.vm.errors.chunknames.001, lua.vm.errors.limits.001          Tier: exact (texts); the Java exception class names inside some texts are part of the text
Pinned build: 42.22 (research-lock.json)
Provenance: spec/PROVENANCE.md, entry "spec/lua-vm/error-texts.md"

## Behaviour

When Lua code fails, `pcall` returns false, the error value, a traceback text and the exception object (four values, spec E9 of the bridge). This spec
lists the error value for 208 common failures, the syntax error texts, chunk names, and the compile limits. Mods compare these texts (1,745 `pcall`
sites in the Workshop mods on the oracle machine), so the wording and the lack of a `file:line:` prefix matter.

## Inputs

A failing construct under `pcall`.

## Outputs

`pcall` results `false, text, traceback, exception`; for compile errors `loadstring` returns `nil, text`.

## Rules

Measured by probe `e01_errors` (tests/oracle/lua_vm/probes/e01_errors.lua), 208 cases; every case with its exact values is in
[expected/error-texts.tsv](expected/error-texts.tsv). The texts below are the first value after `false`. For errors raised by the VM or a library
function the text is `<message>` followed by a space and the Java exception class name (`java.lang.RuntimeException`, or `java.lang.NullPointerException`,
`java.lang.ClassCastException`, `java.lang.StringIndexOutOfBoundsException`) and some messages continue with ` in <name>` before the class name, where `<name>` is the
name of the running function. In the table `JRE` stands for `java.lang.RuntimeException`.

- X1. No position prefix. Runtime errors have no `chunkname:line:` prefix; `error("boom")` gives exactly `boom`, whatever the level (1, 2, 3 or 0) is. The traceback (second
  value) is `at <function name>:<line>\n` lines, for example `at call nil local:55`, and for a loaded chunk `at stdin:1` (no chunk name), `at =mychunk:1`,
  `at @mychunk.lua:1`, `at mychunk:1` (the chunk name exactly as given).
- X2. Calls: calling nil gives `Object tried to call nil in <name> JRE` (local, global, field and method calls alike; a method on a nil object is `attempted index: m of non-table: null JRE`);
  calling a number, string, boolean or table gives `Object 5.0 did not have __call metatable set JRE` (numbers in the Java number text, `5.0`; a table as `table 0x...`);
  `for k in nil` gives `tried to call nil JRE`; `for k in 5` or `{}` gives `tried to call a non-function JRE`; a `__call` that is not a function gives `Tried to call a non-function: 5.0 JRE`.
- X3. Indexing: indexing nil gives `attempted index: <key> of non-table: null JRE` (the key as text: `y`, `1.0` for the number 1, `key` for a variable holding "key"); indexing a function gives
  `attempted index: x of non-table: print JRE`; **indexing a number or boolean gives nil, not an error** (`(5).x`, `(true).x`); assigning a field of nil, a number or a string gives
  `attempted index of non-table JRE`; `t[nil] = 1` raises nothing.
- X4. Arithmetic: `__add not defined for operands in <name> JRE` (and `__mul`, `__mod`, `__pow`, ... by operator; for `"a" + 1`, `{} + 1`, `true + 1`, `nil + 1`); unary minus on nil or a table gives `tried to call nil JRE`;
  division and modulo by zero give inf and nan without error.
- X5. Concatenation: `__concat not defined for operands: <left> and <right> JRE` with the operands as text, nil as `null`, a table as `table 0x...`, `print` as `print`
  (`"a" .. nil` gives `a and null`; `nil .. "a"` gives `null and a`; `"a" .. "b" .. nil` gives `b and null`).
- X6. Length and comparison: `#nil`, `#5`, `#true` give `__len not defined for operand JRE`; every ordering comparison of unlike or unordered values gives `__lt not defined for operand JRE`
  (for `<`, `>`) or `__le not defined for operand JRE` (for `<=`, `>=`), including `nil < 1`, `{} < {}`, `"a" < 1`, `true < false`, `print < print`. `table.sort` of mixed values gives the `__lt` text.
- X7. Numeric `for`: a string bound gives a class-cast message (`class java.lang.String cannot be cast to class java.lang.Double (java.lang.String and java.lang.Double are in module java.base of loader 'bootstrap')`
  and for a table step the same with the table class); a nil bound gives the null-pointer message `Cannot invoke "java.lang.Double.doubleValue()" because "o" is null` and class `java.lang.NullPointerException`.
- X8. `error` and `assert`: `error()` with no argument raises nothing (pcall returns true); `error(nil)` raises nil; `error(42)` raises the number; `error({code = 1})` the table; `error(true)` the boolean;
  `error(print)` the function. `assert(false)`, `assert(nil)` and `assert()` raise `assertion failed`; `assert(false, "custom message")` raises exactly that text; `assert(nil, {1})` raises the table;
  `assert(1, "unused")` returns its arguments.
- X9. Library arguments: a missing argument is `missing argument #N to 'name' JRE` (`string.sub()`, `string.upper(nil)`, `string.byte(nil)`, `math.floor(nil)`, `math.sqrt(nil)`, `string.format("%d", nil)`, `string.format("%s")`);
  a wrong type is `bad argument #N to 'name' (double expected, got nil) JRE` (the type word is `double` for numbers and `string` for strings, and "got" is always `nil` for an unconvertible value:
  `string.sub("abc", "x")`, `math.floor("x")`, `string.format("%d", "x")`, `string.format("%d", {})`; `string.format("%s", {})` and `%s` of a boolean give `(string expected, got nil)`);
  `tostring()`, `tonumber()`, `getmetatable()`, `rawequal(1)`, `type()`, `ipairs()` and `math.floor()` give `Not enough arguments JRE`; `ipairs(nil)`, `pairs(nil)`, `pairs(5)` give `Expected a table JRE`;
  `tonumber("10", 99)` gives `base out of range JRE`; `setmetatable(5, {})` gives `Could not set metatable for object JRE`; `setmetatable(x, 5)`/`rawset(1, 1, 1)`/`rawget(1, 1)`/`setfenv(print, 5)`/`unpack(5)` give a
  class-cast message (`class java.lang.Double cannot be cast to class se.krka.kahlua.vm.KahluaTable (...)`); `unpack(nil)`, `table.insert(nil, 1)`, `table.remove(nil)`, `table.concat(nil)` give a null-pointer
  message (`Cannot invoke "se.krka.kahlua.vm.KahluaTable.len()" because "t" is null`; `"table"` for `table.concat`); a protected metatable gives `cannot change a protected metatable JRE` (and `getmetatable` returns the protecting value);
  `setfenv(1000, {})` and `getfenv(1000)` give `Level too high JRE`; `string.rep()` gives the null-pointer text; `string.rep("x", "y")` the class-cast text; `string.len(12345)` gives `__len not defined for operand JRE`
  (a number is not a string for `string.len`; `string.sub(12345, 2, 3)` works and gives `23`; `#tostring(12345)` is 5); `string.len({})` is 0.
- X10. Quiet cases (no error): `select(0)`, `select(-1, 1, 2, 3)` return normally; `table.insert({}, 1, 2, 3)` and `table.insert({}, 5, 1)` do not fail; `table.concat({{}})` gives `null`, and
  `table.concat({1, 2}, ",", 1, 5)` gives `1,2,null,null,null`; `table.sort({3, nil, 1})` does not fail; `string.char(-1)` is the unit 65535; `string.find("a", ")")` is nil; `string.find("a", "(a)%2")` and a pattern with 40
  captures return nil; `string.gsub("a", "a", "%")` returns the replacement text; a replacement function returning a table gives `null` in the result; `math.max()` returns nothing; `require("no/such/module")` returns nothing;
  `("abc")[1]` is nil, `("abc").len` is the function; `os.exit()` raises an error with an empty message (the function does not exist).
- X11. Pattern errors: `string.find("a", "[")` gives `java.lang.RuntimeException: malformed pattern (missing ']') JRE`; `"("` gives `JRE: unfinished capture JRE`; `"%"` gives `JRE: malformed pattern (ends with '%') JRE`;
  `"%b"` gives `JRE: unbalanced pattern JRE`; a bad replacement `string.gsub("a", "a", true)` gives `JRE: string/function/table expected, got true JRE`; `"(a)"` replaced by `"%2"` gives
  `se.krka.kahlua.vm.KahluaException: invalid capture index JRE`; `string.gsub("a", nil, "x")` gives `JRE: missing argument #2 to 'gsub' JRE`.
- X12. Metamethod errors pass through: an error raised in `__index`, `__newindex`, `__tostring`, a sort comparator is the raised value unchanged (`idx`, `ni`, `ts`, `cmp`); `__index` and `__newindex` loops give `loop in gettable JRE` and
  `loop in settable JRE`; `__eq`, `__lt` (result a non-boolean is truthy), `__concat`, `__len` (the `#` of a table with `__len` returns 0: the metamethod is ignored for `#`) and `__unm` metamethods behave as in Lua 5.1 except `__len`.
- X13. `loadstring` returns `nil, text` and never raises for bad source: `[string "x = = 1"]:1: unexpected symbol near `=``; an unfinished string `[string "x = 'abc"]:1: unfinished string near `<eof>``; `if x then`
  gives `'end' expected near `<eof>``; `x = [[abc` gives `unfinished long string near `<eof>``; `x = 1.2.3` gives `malformed number near `1.2.3``; `'\999'` gives `escape sequence too large near `'``; `break` outside a loop gives
  `no loop to break near `<eof>``; `goto x` gives `'=' expected near `x``; the line number is the line of the error (3 for the third line). A non-string argument gives the class-cast message (number) or `No source given` (nil); an
  empty string returns a function. The token is quoted with a backquote at the start and a quote at the end.
- X14. Chunk names: with no name the syntax error names the chunk `[string "<first line of source, cut with ...>"]`; a given name is used **exactly as given** with no `=`/`@` interpretation: `mychunk:1: ...`, `=mychunk:1: ...`,
  `@mychunk.lua:1: ...`. Runtime errors never carry the name in the value; only the traceback does (X1).
- X15. Compile limits: 200 local variables per function (`main function has more than 200 local variables`, reported at line 201 for the probe) and 60 upvalues per function (`function at line 63 has more than 60 upvalues`) behave
  as Lua 5.1; 200 locals and 60 upvalues compile, 201 and 61 do not. Other limits (nesting, constants, size): see [limits](limits.md).

## Quirks

The Java class names and the odd `in <name>` suffix are part of the text a mod can read (`Q104`).

## Ranges and edge cases

The text of a Java address (`table 0x114970877`, `closure 0x...`) varies between runs and is masked in the expected file.

## Randomness

None.

## Lua-visible API

`pcall`, `error`, `assert`, `loadstring`.

## Harness

`python3 tests/oracle/lua_vm/run.py e01_errors --auto`.
