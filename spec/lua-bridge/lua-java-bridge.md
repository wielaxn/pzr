# Lua-Java bridge: calling Java objects from Lua

Ledger ids: lua.bridge.values.001, lua.bridge.calls.001, lua.bridge.overloads.001, lua.bridge.errors.001,
lua.bridge.classtables.001, lua.bridge.collections.001, lua.bridge.reflection.001          Tier: exact
Pinned build: 42.22 (research-lock.json)
Provenance: spec/PROVENANCE.md, entry "spec/lua-bridge/lua-java-bridge.md"

## Behaviour

Lua code reaches the engine through "Java objects": values that are not Lua tables but handles to engine objects
(a list, an item, a zombie, an enum constant, a class). A Lua script calls methods on them with `obj:method(args)`,
calls static functions with `Class.function(args)`, builds objects with `Class.new(args)`, reads constants from the
global table named after a class (`Math.PI`, `IsoDirections.N`), and replaces methods through the global
`__classmetatables`. This spec is the observable contract of that bridge: which Lua values reach which parameter,
which value comes back, which overload runs, what happens on a bad call, and what a mod can replace. Everything
here was measured on the stock dedicated server (build 42.22) with probes written for this project
(tests/oracle/bridge/probes/b01 to b15, outputs in `.local/golden/bridge/`); a rule marked "(source only)" was not
reproduced by a probe.

In the rules, "Java value" means an engine object seen from Lua. Method names such as `size` or `get` are the
Lua-visible API names (class D). `T` marks a measured example as `call => result`.

## Inputs

Lua values (nil, boolean, number, string, table, function, Java value), the object or class the call is made on,
and the number of arguments.

## Outputs

Zero or more Lua values, or a Lua error, plus an entry in the server log for some failures (rule E5).

## Rules

### V. Values crossing the bridge

- **V1 Lua numbers are 64-bit floats, and so is everything numeric that comes back.** Every number a method
  returns (integer of any width, floating point of any width, character code) reaches Lua as a number. A 32-bit
  float is widened exactly: `Float.valueOf(0.1)` gives `0.10000000149011612`; `Vector2.new(0.1,0.2):getX()` gives
  the same. A 64-bit integer above 2^53 is rounded: `Long.parseLong("9007199254740993")` gives
  `9007199254740992`. A Java character returns as its code. (b04, b08.)
- **V2 Return values by Java type.** boolean returns a Lua boolean; text returns a Lua string; null returns nil
  (a call that returns null yields exactly one nil value: `ArrayList.new():get(0)` on a list holding null gives
  `n=1 nil`); a method with no result yields no values at all (`select("#", al:clear())` is 0). Anything else
  (object, enum constant, collection, iterator, class) returns as a Java value handle. (b01, b11.)
- **V3 Java arrays come back as new Lua tables.** An array result (`list:toArray()`, `IsoDirections.values()`,
  `Perks` lists) becomes a plain Lua table with indices from 1, its elements converted by these same rules; the
  table has no metatable, `#` and `ipairs` and `pairs` work, and each call returns a new table (`values() ==
  values()` is false). Writing to the table does not change anything in the engine. (b06, b07, b12.)
- **V4 Java values keep identity.** The same engine object returned twice compares equal with `==`, and works as a
  table key (`t[l:get(0)]` finds the entry stored with the original). Two different objects that are equal by value
  (two `Vector2.new(1,2)`) are not `==` in Lua; `a:equals(b)` is true. `type()` of any Java value is `userdata`;
  `tostring()` gives the object's own text (`[a, b]` for a list, `N` for an enum constant, `class java.util.ArrayList`
  for a class). A Java value is truthy. (b01, b07, b08.)
- **V5 Lua number into a numeric parameter.** A number given to an `int`, `long`, `short`, `byte` or `char`
  parameter is cut toward zero and saturates at the type's limits; NaN becomes 0. A number given to a `float`
  parameter is rounded to the nearest 32-bit float; to a `double` parameter it is kept. T `Integer.toString(255.9)
  => "255"`; `Integer.toString(-1.5) => "-1"`; `Integer.toString(2^31) => "2147483647"`; `Integer.toString(-2^31-1)
  => "-2147483648"`; `Integer.toString(0/0) => "0"`; `Long.toString(2^63) => "9223372036854775807"`; `al:get(1.5)`
  reads index 1; `al:add(1.5,"y")` inserts at index 1. (b04, b06.)
- **V6 A number never converts to text or to a boolean, and text or a boolean never converts to a number.**
  `getText(5)`, `al:get("1")`, `al:get(true)` and `Integer.parseInt(12)` are rejected (rule E1). Lua 0 and 1 are not
  booleans. (b04, b07, b11.)
- **V7 A number given to a parameter of type `Object` stays a Lua-visible double.** `al:add(5)` stores 5.0
  (`toString` gives `[5.0]`); `al:contains(5)` and `al:contains(5.0)` are both true; map and set keys are doubles
  (`m:put(1,"a")`, `m:get(1.0)` finds it; `m:get("1")` does not). A string, boolean, table, function or Java value
  given to an `Object` parameter is stored unchanged: a table or function put into a list or map comes back as the
  same table or function (`==` true). (b01, b06.)
- **V8 nil.** nil given to a reference parameter (`Object`, text, class types) is null (`al:add(nil)` stores null,
  `m:put(nil,"n")` and `m:get(nil)` work). nil given to a primitive parameter makes the call fail inside the engine
  and follow rule E3 (no values, no Lua error): `Math.abs(nil)`, `v:setX(nil)` (x unchanged), `Integer.toString(nil)`,
  `al:get(nil)` all yield n=0. nil given to a constructor primitive parameter raises a Lua error (rule E4). (b01, b04, b07.)
- **V9 Java value into a parameter of a class type.** The argument must be a Java value of that class or a subclass
  or implementor (`ArrayList:addAll(linkedList)` works); otherwise the call is rejected with `expected argument of
  type <Class>, got <Class>` (rule E1). A static-constant userdata of integer type (V12) is accepted where an `int`
  or `long` is expected (`Math.abs(Integer.MAX_VALUE)` works) and rejected where a `float` is expected. (b08.)
- **V10 A Lua function is not converted to a Java interface.** `al:removeIf(f)` fails with `expected argument of
  type Predicate, got LuaClosure`; `al:sort(f)` with `Comparator`; `al:sort(nil)` sorts naturally; `al:forEach(f)`
  is not usable. A Lua function can be stored in a list (`al:add(f)`) and returns as the same function. (b08.)
- **V11 A Lua table is converted to a Java array parameter.** If every element 1..#t is assignable to the array's
  element type, a Java array of length #t is built and filled; otherwise the call is rejected. T
  `al:toArray({"x","y","z"})` returns a table with 2 entries (the list's elements, the rest null) because the new
  array has 3 slots. A table is not accepted for a list, set or map parameter (`al:addAll({1,2})` is rejected, rule
  E1/E2). (b06, b08, b12.)
- **V12 Static members are published raw, so only some look like Lua values.** `Class.NAME` constants are read from
  the class table. A constant of type double, boolean or text is an ordinary Lua number, boolean or string
  (`Math.PI`, `Double.MAX_VALUE`, `Boolean.TRUE`, `ResourceLocation.DEFAULT_NAMESPACE`). A constant of any other
  numeric type (`int`, `long`, `float`, `short`, `byte`, `char`) is a Java value (userdata): `tostring()` shows the
  number (`2147483647`), it can be passed to Java methods (`Math.abs`, `Integer.toString`), but `== 2147483647` is
  false, `+`, `<`, `..` raise errors, `tonumber` gives nil, `string.format("%d", x)` and `math.floor(x)` fail, and it
  is not the same table key as the number. Measured over the 997 class tables of the pinned build: 264 numbers, 154
  booleans, 213 strings, 856 integer-looking and 582 decimal-looking userdata, 9,202 other userdata (mostly enum
  constants), 193 nested-class tables, 11,373 functions. (b04, b07, b08.) (quirk Q072)
- **V13 Enum constants** (`IsoDirections.N`, `Perks.Axe`) are Java values: `==` compares identity, usable as table
  keys, `tostring` and `:name()` (where exposed) give the constant's name, `:ordinal()`, `:compareTo(other)` work
  (`N:compareTo(S)` is -4); `Enum.values()` returns a Lua table (V3) and `Enum.valueOf("E")` the constant (an
  unknown name yields no values, rule E3). Nested enums are reached through the owner class (`PerkFactory.Perks`)
  or directly by their short name (`Perks`) when that name is free. Enum text cannot be concatenated with `..`
  (an error), only through `tostring`. (b07.)
- **V14 Numbers and booleans are objects of their Java wrapper classes.** `(5):getClass()` and
  `Integer.valueOf(1):getClass()` give the class of `Double`; `true:getClass()` gives `Boolean`; numbers can call the
  methods of `Double` (`Integer.valueOf(300):byteValue()` is 44). A string or a table cannot be called as an object
  (`("abc"):length()`, `({}):getClass()` fail with an empty-message error, rule E6); strings only have the Lua
  string functions. (b08.)

### C. Making calls

- **C1 Instance call.** `obj:method(a,b)` and `obj.method(obj,a,b)` are the same. The self argument must be an
  instance of the class that owns the method table; otherwise the call fails with `<name>: Expected a method call
  but got a function call. Correct syntax: <return type> obj:<name>(<parameter types and names>)` (rule E1; a
  line break follows the syntax text). This also happens for `al.size()` (forgot self), `al.size(5)` and
  `ArrayList's size` called with a LinkedList. (b01, b11.)
- **C2 Static call.** `Class.function(a,b)`. The colon form passes the class table as the first argument and fails
  as an overload mismatch (E2): `Math:abs(-5)`. Global functions (`getPlayer`, `getCell`, `isServer`, `ZombRand`,
  `getText`, `instanceItem`, `triggerEvent`, ...) are plain Lua globals that hold a Java function; they can be
  reassigned like any global (`isServer = function() return "hooked" end` takes effect for later Lua calls). (b04, b07, b11.)
- **C3 Constructors.** `Class.new(args)` picks among the constructors by rule O. Constructing a Java value does not add
  it to the world. A class table has only `class`, `new` (when it has a public constructor) and static members:
  `keys(ArrayList)` is `class,new`. (b02, b07.)
- **C4 Argument count is checked exactly.** Too few or too many arguments fail with `expected N argument(s), got M`
  (singular for 1; self not counted): `al:get()` "expected 1 argument, got 0"; `al:size(1)` "expected 0 arguments,
  got 1" (also for nil); `al:set(0)` "expected 2 arguments, got 1". (b01, b11.)
- **C5 Exception to C4.** A static function or constructor that takes no parameters, called with exactly one
  argument, ignores the argument: `isServer(1)`, `Math.random(5)` and `Vector2.new(5)` succeed (the last gives a
  (0,0) vector). With two or more arguments the C4 error appears (`Math.random(5,6)` "expected 0 arguments, got 2").
  Instance methods never ignore an extra argument. (b11.) (quirk Q074)
- **C6 Unknown names.** Reading a name the method table lacks gives nil (`al.nosuch`, `st.nosuch`); calling it
  (`al:nosuch()`) fails with an error whose message text is empty (rule E6). Instance fields are not visible:
  `v.x` is nil for a vector whose x exists, and `v.x = 5` raises `attempted index of non-table` (unless the class
  has a `__newindex`, M5). (b01, b07, b13.)
- **C7 Inherited methods** are in each class's own method table (M2), so subclasses see their parents' public
  methods and `getClass`, `hashCode`, `equals`, `toString` of Object; an unexposed class (a map's key set) has no
  methods at all (K2).

### O. Choosing among overloads

A name with several Java signatures is one Lua function that picks a signature per call. Candidates are ordered by
parameter count, highest first, signatures made only of `int` parameters after the others of the same count, and
otherwise in the order the Java runtime lists the class's methods (stable, not related to the declared order or
to type width). The pick is made in three passes; the first candidate to succeed runs.

- **O1 Pass 1, exact types.** A candidate matches when every argument already is an instance of the declared
  parameter class. Lua numbers are double objects, so a number matches `Object`, `Number`, `Double` parameters but no
  primitive parameter. Text matches text and `Object`; nil matches any reference parameter; a Java value matches its
  class or supertypes. For methods with a self, the self counts.
- **O2 Pass 2, primitives.** A candidate matches when numbers meet numeric primitive parameters (any of byte, short,
  int, long, float, double, char; never boolean), booleans meet boolean parameters, and nil only meets reference
  parameters.
- **O3 Pass 3, conversion.** Each remaining candidate is tried with full conversion (V5 to V11); the first that
  converts every argument runs.
- **O4 No candidate, and every failure of an overloaded name.** If no candidate of the name runs, the call fails with
  `No implementation found for function: <name>(<args>))` where each argument is printed as `class <Java class> <value>`
  separated by commas, the self first for instance calls, and two closing parentheses. T `Math.abs("-5")` =>
  `... abs(class java.lang.String -5))`; `al:add()` => `... add(class java.util.ArrayList [a]))`; `al:add(1,2,3)`.
  **This text is used for every failure of a name that has more than one signature, including when exactly one
  signature has the right number of parameters and one argument cannot be converted** (`al:add("a","b")`,
  `Integer.parseInt(5)`, `Integer.toString(5,"x")`, `PZMath.clamp("a",0,1)`, `TemplateText.RandNext("a","b")`). Constructors
  count as overloaded when the class has more than one (`Vector2.new("a","b")` gives the same text). The conversion
  text (`expected argument of type <Simple class>, got <Simple class>`, E1) appears only for a name with a single
  signature: `al:get("1")`, `Math.pow("a",1)`, `PZMath.sqrt("x")`, `getText(5)`, `getSpecificPlayer("a")`,
  `Boolean.parseBoolean(1)`, `al:subList(0,ll)`, `al:sort(5)`. Measured over 72 failing calls (b17): 61 overloaded-name
  failures all gave "No implementation found" and 0 gave the conversion text; 19 single-signature failures all gave the
  conversion text; the wrong-count message (C4) only for single-signature names. The earlier statement of this rule
  (the conversion message of a right-count candidate is reported instead) was not reproduced by any case and is dropped.
  The printed class for a Lua table is `se.krka.kahlua.j2se.KahluaTableImpl`, with the table's own text.
- **O5 Consequence: a number can never pick a by-object overload over a by-primitive one in pass 1.** `al:remove(1)`
  removes the element equal to 1.0 and returns a boolean (false when absent); there is no way to remove by
  position from Lua through `remove`. `al:add(0,"z")` (two arguments) inserts at 0 and returns nothing. (b06.)
- **O6 Numeric overloads of the same count are decided by the runtime's method order**, so the width of the chosen
  signature must be measured per function. `java.lang.Math` (1 = value for 2.5 | 2^40+0.5 | 0.1 | 2^31+5 identifies
  the width): `abs`, `ulp`, `nextUp`, `scalb`, `clamp` use the `float` signature (`Math.abs(0.1)` is
  `0.10000000149011612`); `round` uses `double` returning a 64-bit integer; `max`, `min`, `addExact`, `subtractExact`,
  `multiplyExact`, `floorDiv`, `floorMod`, `ceilDiv`, `ceilMod`, `negateExact`, `incrementExact`, `decrementExact`,
  `absExact` use the `long` signature (`Math.max(1,2.5)` is 2; `Math.addExact(2^31,1)` is 2147483649); `copySign`
  and `nextAfter` use `double`. `Integer.toString/valueOf/toHexString/bitCount`
  use `int`, `Long.*` use `long`, `Float.toString` uses `float` (`Float.toString(1/3)` is `0.33333334`),
  `Double.toString` uses `double`. Table in `.local/golden/bridge/b10_overload_numeric.txt`. The game's own classes: O6a. (b10.) (quirk Q075)
- **O6a The same measurement for the game's own classes** (b16, 8 runs; the helper list of signatures from the
  `api_signatures` golden gives every public declared method of the 616 classes that could be listed). Of 11,162 groups
  (class, name, static or not), 33 have candidates that differ only in numeric parameter width. 23 of the 33 can be
  observed from a server script; for 10 the result does not show which one ran (the vector classes `set` with double or
  float store a float either way: 4 groups; a cell's `getGridSquare` with double or int needs a loaded square, none was
  loaded: 1; the tooltip item's and the text object's colour and value setters have no getter: 5). The pick, by group:
  `PZMath.clamp` (double, float, int, long) runs the `long` signature; `PZMath.floor`, `PZMath.fastfloor` (double,
  float) run `double`; `PZMath.abs`, `PZMath.max` and `PZMath.min` with 2, 3, 4 and 5 arguments (float, int) run `float`
  (9 groups); `ClimateManager.clamp` (float, int) and `TemplateText.RandNext` with 1 and 2 arguments (float, int)
  run `float`; `KahluaUtil.toDouble` (double, long) runs `double`; `DebugType.print` and `println` (char, double,
  float, int, long) run `double`; the instance and static `GameTime.clampHours` (double, float) run `double`; the
  instance `GameTime.minHours` and the static `GameTime.minHours` and `checkHours` (double, float) run **`float` in
  most runs and `double` in some**. Integral and fractional argument values pick the same signature (6 checks).
  **No width rule explains the pick**: of the 20 stable groups `double` wins 7 (against float, long, int, char), `float` wins 12 (against int), `long`
  wins 1 (against double, float and int), so it is neither the widest, the narrowest nor the first in the helper's
  listing of declared methods (the listing order itself changes between runs for some classes, see below). **The pick is not stable
  between server runs for the 3 GameTime `minHours`/`checkHours` groups** (8 runs: inst `minHours` double in 6, float in 2; static
  `minHours`/`checkHours` float in 7, double in 1) and was identical in all 8 runs for the other 20 groups, and in 4 runs of
  b10 for java.lang. A probable cause was measured in part: the reflection helper's own listing of a class's declared methods (the order
  the runtime reports them) has the same set but a different order between two server runs for 6 of 25 classes compared
  (b20, chunk run twice); that the candidate order follows it is a guess from the instability. Consequence: the engine cannot reproduce a fixed rule; give
  each group the majority pick from the golden (`.local/golden/bridge/b16_game_overloads.txt` and the `b16_runs`
  folder) and treat the three unstable groups as undefined (a mod must not depend on them). Groups whose candidates also
  differ in other ways, and groups on the 431 classes that could not be listed, were not covered. (b16, b10.)
- **O7 Strings versus numbers.** `Integer.valueOf(5)`, `Integer.valueOf("5")` and `Integer.valueOf(5.5)` all work;
  `Integer.parseInt("ff",16)` works and `Integer.parseInt("ff","16")` fails (O4); `Integer.toString('5')` fails (O4).
  (b04.)

### E. Errors and where they show

- **E1 Bad arguments raise a Lua error.** Wrong count (C4), wrong self (C1), wrong type for a single signature
  (`expected argument of type <Simple class name>, got <Simple class name>`) and no overload (O4) are all Lua
  errors. With `pcall(f)` the results are `false`, the message, a traceback text and the exception object (E9 gives
  the same four values for every kind of error). The
  message is `<text> java.lang.RuntimeException` (the class name of the wrapped exception is appended with a
  space), the traceback has one `at <name>` line per frame, and the fourth result is a Java value whose
  `tostring` is `java.lang.RuntimeException: <text>`. Simple class names printed: `String`, `Double`, `Boolean`,
  `LuaClosure`, `KahluaTableImpl` (a Lua table), the Java class name for Java values. (b01, b11, b14.)
- **E2 Without `pcall`** such an error ends the running Lua function and propagates to its caller like any Lua
  error; for an event handler the engine logs it and continues with the next handler (E7).
- **E3 An exception thrown inside the Java method is not a Lua error.** The engine logs it (an `ERROR` block with
  the Lua stack, then the Java exception and Java stack) and the call returns no values; the Lua code carries on
  and `pcall` reports success. T `al:get(99)`, `al:get(-1)`, `Integer.parseInt("x")`, `Math.toIntExact(2^40)`,
  `ArrayList.new():iterator():next()`, `LinkedList.new():getFirst()`, `List.of(1):add("x")`, `IsoDirections.valueOf
  ("bad")` all give n=0. An expression `x = list:get(99)` makes x nil; `f(list:get(99))` receives no argument;
  `{list:get(99)}` is empty; `tostring(list:get(99))` raises Lua's "Not enough arguments". Failures while
  converting the return value are treated the same way. (b01, b04, b06, b07, b11.) (quirk Q073)
- **E4 Constructors differ: their exceptions are Lua errors.** `ArrayList.new(-1)` raises
  `java.lang.IllegalArgumentException: Illegal Capacity: -1 java.lang.RuntimeException`; `Vector2.new(nil,nil)` raises an
  IllegalArgumentException text. (b07.)
- **E5 What is logged.** Every E1 error and every E3 exception also writes one `ERROR` entry with a Lua stack dump
  to the server log at the time, even inside `pcall`. (b01.)
- **E6 Calling nothing.** Calling nil, a missing method, or a method on a number or string that lacks it
  (`n:foo()`, `("s"):foo()`, `al:nosuch()`, `undefined()`) raises an error whose message is empty text followed by the
  exception class (` java.lang.RuntimeException`): the readable text goes only to the log. Indexing nil reads
  `attempted index: <key> of non-table: null` (for `nil.foo`, `nil:foo()`, `t.a.b`); writing to a field of nil or of a
  Java value reads `attempted index of non-table`. Operators on a Java value (`+`, `<`, `..`, `-`, `#`, `()`) fail with
  `__add not defined for operands in <expression>`, `__lt not defined for operand`, `__concat not defined for
  operands: <a> and <b>`, `__len not defined for operand`, `Object did not have __call metatable set`, and
  `tried to call nil` (unary minus). `pairs`, `ipairs` and `next` on a Java value fail with `Expected a table`;
  `rawget` on one raises a Java class-cast message. (b01, b08.)
- **E7 Events.** `triggerEvent(name, a, b, c, d)` calls every handler added with `Events.<name>.Add(f)` in
  order with the given values converted as Lua values (V2), at most four arguments (five fails with O4);
  `Events.<name>` for an unknown event is nil, and `triggerEvent` of an unknown name does nothing. An error
  inside a handler is logged and the following handlers still run. A handler receives exactly the values passed,
  missing ones nil; a Lua table passed in arrives as a table. (b09.)
- **E8 Failed-call bookkeeping bug.** After a failed overloaded call (O4) a later failed single-signature call can
  poison the next calls with the same parameter count: they fail with the earlier call's message even though their
  arguments are valid; the number of poisoned calls grows with the number of earlier O4 failures. Measured:
  after one O4 failure then `al:get("1")`, the following `al:get(0)` failed with `expected argument of type int, got
  String`; after three O4 failures, the next four calls failed. It stops when the poisoned entries have been used up.
  (b05; quirk Q071.)
- **E9 `pcall` returns four values on failure, for every kind of error.** `pcall(f, ...)` returns `true` followed by all
  of f's results on success (`true` alone when f returns nothing). On failure it returns exactly four values: `false`,
  the error value, a traceback text, and an exception object (a Java value, `type` is `userdata`). This holds for
  errors raised by `error`, by `assert`, by the VM (indexing nil, calling nil, arithmetic, comparison, concatenation,
  length, writing a field of a non-table), by the string, `tostring`, `tonumber`, `setmetatable`, `unpack` library
  functions, by an error raised inside a metamethod, by a chunk made with `loadstring` and run later, by calling a
  non-function through `pcall` itself, and by every bridge error (E1, E4, C6). It is not limited to bridge calls.
  Measured over 51 failing `pcall`s (b14): 51 returned exactly 4 values. A Java method that throws is not an error (E3: `pcall` reports success with no values).
  T `pcall(error, "x")`, `pcall(function() local t; return t.x
  end)`, `pcall(al.get, al, "1")`, `pcall(nil)` all give n=4.
  - **Second value (the error value).** For `error(v)` and `assert(false, v)` it is `v` itself, unchanged and of its own
    type: a string without any suffix, a table (its own type; identity not compared), a number, a boolean `false`, a function, a Java
    value, nil (`error(nil)` gives n=4 with nil second). `assert(false)` gives `assertion failed`. For an error the VM or
    the bridge raises, it is a string `<text> <exception class name>`: `attempted index: x of non-table: null
    java.lang.RuntimeException`, `Object tried to call nil in <function name> java.lang.RuntimeException`, `__add not
    defined for operands in <function name> ...`, `Not enough arguments ...`, `bad argument #2 to 'format' (double
    expected, got nil) ...`, `base out of range ...`, `Stack overflow ...`. A failing library function that hits an
    internal fault gives the Java exception class of the fault (`string.rep()` gives a message ending in
    `java.lang.NullPointerException`). `error("m", 0)` and `error("m", 2)` give `m` without any prefix (no file or line
    prefix is ever added).
  - **Third value (traceback text).** A string with one line per frame, each `at <name>` or `at <name>:<line>` and ending
    in a line break, innermost first, starting with `at error` for an error raised by `error` or `assert`, and with the
    name of the library or bridge function (`at get`, `at format`, `at new`, `at tostring`) for errors raised by those. When
    the error is raised by calling a non-function directly through `pcall(nil)`, the text is empty. When `error` is given a
    level argument the text starts with that digit (`0at error...`, `2at error...`). Frame names and line numbers are
    not stable across probes; compare only the shape.
  - **Fourth value (exception object).** A Java value; `tostring` is `<exception class>: <text>`. For `error(v)` and
    `assert` the class is the VM's own exception (`se.krka.kahlua.vm.KahluaException`) and the text is `tostring(v)`
    (`42.0` for the number 42, `nil` for nil, `table 0x...` for a table). For VM and bridge errors the class is
    `java.lang.RuntimeException` and the text is the message without the class suffix (for bridge errors the text is the
    same as in E1). `instanceof(e, "Exception")` is true and `instanceof(e, "RuntimeException")` false even for a
    RuntimeException; `e:getMessage()` and `e:getClass()` fail with `attempted index: ... of non-table`, so a Lua
    script can print the object but not call methods on it.
  - **Not errors.** `error()` with no argument raises nothing (`pcall` returns `true` alone). `loadstring("x = = 1")` returns `nil`
    and a message string (`[string "x = = 1"]:1: unexpected symbol near ...`) as ordinary results, not an error.
  - **Nesting.** A `pcall` inside a function returns its four values to that function like any call
    (n=6 for `true` plus the inner call's `false` and three more). Re-raising with `error(msg, 0)` keeps the message
    unchanged; re-raising the fourth value as the error value works and `tostring` of it nests the text.
  - **Missing library.** `xpcall`, `debug` and `debug.traceback` are nil on the server (b14: `type(xpcall)` is nil).
  - **Coroutines are different.** `coroutine.resume` of a coroutine that fails returns three values (`false`, message,
    traceback), no exception object. A VM error inside a coroutine keeps the E9 message text without the class suffix
    (`attempted index: x of non-table: null`). An `error(...)` or a bridge error inside a coroutine gives the message
    `Internal Kahlua error - coroutine changed in pcall` instead of the error value, and the failing coroutine state breaks
    the probe runner afterwards (the scenario never finished: do not test it again in a harness). (b14, b15; origin of
    the coroutine case unexplained beyond the measurement.)
  - **When `pcall`'s target is a Java function itself** (`pcall(al.get, al, "1")`, `pcall(error, "x")`) the message is
    `<exception class> <text> in <function name> java.lang.RuntimeException` (for `pcall(error,"direct")`:
    `se.krka.kahlua.vm.KahluaException direct in error java.lang.RuntimeException`), the traceback is `at <name>\n`
    only, and the exception object text is `java.lang.RuntimeException: <that message without the suffix>`.
    The same call from inside a Lua function gives the plain E1 forms. (b14.)

### M. Class method tables and hooking

- **M1 `__classmetatables`** is a Lua table whose keys are class values (`ArrayList.class`) and whose values are
  the metatables of every instance of that class. The pinned build has 1,044 entries (more than the number of class
  global tables, because nested and unnamed-global classes are included). `getmetatable(obj)` returns the entry of
  the object's exact class (`getmetatable(al) == __classmetatables[ArrayList.class]` is true). A metatable is an
  ordinary Lua table, not protected, with the single key `__index` (some classes also carry `__newindex`, M5).
- **M2 `__index` is a plain Lua table from method name to function**, one table per class. It holds every public
  method of the class including inherited ones (ArrayList: 40 names, HandWeapon: 918, InventoryItem: 646). Parent
  and child tables hold different function values for the same method (`HandWeapon.getName ~= InventoryItem.getName`).
  A table has no metatable of its own.
- **M3 Replacing a method.** Assigning `__classmetatables[C.class].__index.m = f` changes `m` for every existing
  and future instance of exactly class C, immediately (`st.size(st)` and `st:size()` both use it). The old function
  can be saved and called from the new one (wrapper pattern, `old(self, i)` works). Setting it back restores the
  original. The change is not inherited: replacing `InventoryItem.getName` leaves an axe (HandWeapon) and an apple
  (Food) unchanged; to hook all items a mod must replace the method in every concrete class table it cares about
  (HandWeapon replaced: the axe changes, the apple does not).
- **M4 Java code never sees a replacement.** Java code that calls the method itself (a list's `addAll`, `toString`)
  uses the original; only calls written in Lua go through the table. (`addAll(list)` after replacing `size` on the
  source list still copies one element.)
- **M5 Metatable keys are honoured when added.** Adding a new name to `__index` makes it callable on instances;
  setting `__index` to another table or to a function takes effect; setting `__tostring`, `__eq`, `__len`, `__add`,
  `__concat`, `__lt`, `__call`, `__newindex` on the metatable makes the corresponding operator work on instances.
  Setting `__index.m = nil` removes the method (the call then fails with the empty-message error E6).
  `setmetatable(javaValue, t)` fails with `Could not set metatable for object`. (b03.)
- **M6 `.class`.** `Class.class` in the class table holds the class value (userdata). `javaValue:getClass()` returns
  the same value (`ArrayList.class == al:getClass()` is true). It prints as `class java.util.ArrayList`. A class
  value has no metatable and no methods (`ArrayList.class:getName()` fails with `attempted index: getName of
  non-table`), and it is the key type of `__classmetatables`. `al.class` (via the instance) is nil. (b01, b02.)
- **M7 `instanceof(obj, "ClassName")`** is a global function using the simple class name (`ArrayList`, `List`,
  `InventoryItem`, `HandWeapon`, `Double`): true for the class and its supertypes, false for unknown names, nil or a
  Lua table or string (`instanceof("s","String")` is false). (b07.)
- **M8 Oddities.** The entry for `java.util.Vector` is not an ordinary class table: its keys are `__index`
  (a function), `__len`, `__metatable` = "restricted", `__newindex`, `new`, `push`; there is no global `Vector`. The
  `java.util.Stack` entry holds `__index` and `__newindex`. Do not assume the ordinary shape for these two. Class
  global names that collide with nested classes resolve to the nested class (`String` is a nested attribute type,
  `Map` a nested item-key table; `Object`, `Class`, `Character`, `Collections`, `Arrays`, `System`, `Random` are
  nil). (b02, b06, b13.)

### K. Collections

- **K1 Exposed collection types.** `ArrayList`, `List` (interface; `List.of(...)`, `List.copyOf(c)`), `LinkedList`,
  `Stack`, `HashMap`, `HashSet` and iterators of those were probed and are callable (`LinkedHashMap` and `EnumMap`
  are also exposed; not probed). Method
  tables come from the nearest exposed class or interface. `List.of(nil)` fails inside (E3), `List.of(1,2,3)` takes
  its arguments as varargs, results are immutable (mutators yield no values).
- **K2 Unexposed types have no methods.** A map's `keySet()`, `values()` and `entrySet()` return values that print
  (`[k, 1.5]`) but whose methods cannot be called (`attempted index: size of non-table: [..]`); the only ways to read
  them from Lua are `tostring`, passing them to Java, or `HashMap:toString()`. Lists, sublists and iterators from
  lists are callable.
- **K3 No Lua iteration protocol.** `pairs`, `ipairs`, `next`, `#` and indexing with `[i]` do not work on Java
  collections (`[0]` and `[1]` read nil). Iteration is the Java way: `for i = 0, l:size() - 1 do l:get(i) end` or
  `local it = l:iterator(); while it:hasNext() do x = it:next() end`. `it:next()` past the end yields no values (E3).
  `it:remove()` works. `l:toArray()` gives a Lua table (V3) that can use `ipairs`.
- **K4 Behaviour of the Java collections** is Java's: ordered lists; hash maps iterate in hash order (not
  insertion order), accept a nil key, `put` returns the previous value or nil; `HashSet:add` of an existing value
  returns false (so `add(1)` then `add(1.0)` gives true then false). Keys that are Lua tables compare by identity.
  `m:put(1,"one"); m:get(1)` works because 1 is the double 1.0 (V7).

### R. Reflection helpers

- **R1 The reflection helpers work only in debug mode.** `getNumClassFunctions`, `getClassFunction`,
  `getNumClassFields`, `getClassField` and `getClassFieldVal` return no values on a normal server (`isDebugEnabled()`
  false) and work when the server runs with `-Ddebug=true` (`getNumClassFunctions(ArrayList.new())` 65,
  `getClassFunction(l,0)` is a Java value printing `public boolean java.util.ArrayList.remove(java.lang.Object)`;
  `getNumClassFields(Vector2.new(1,2))` 2, field 0 prints `public float zombie.iso.Vector2.x`; private fields are
  readable). Both fields and methods are gated (answers the
  open item in docs/design/lua.md). The helpers take an instance, so a class with no instance in hand cannot be listed.
  (b09 plain and debug runs.)
- **R2 `isDebugEnabled()`** is the debug-mode flag; `getCore():getDebug()` agrees. (b09.)

## Quirks

Q071 (argument-pool bookkeeping bug E8), Q072 (static numeric constants are userdata, V12), Q073 (Java exceptions
inside a method are swallowed, E3), Q074 (zero-parameter static call ignores one argument, C5), Q075 (numeric
overload width follows the runtime's method order, O6).

## Ranges and edge cases

- NaN and infinities: `Math.abs(0/0)` returns NaN; NaN to an int parameter is 0; infinity saturates (V5).
- Booleans: only the Lua booleans reach a boolean parameter; `Boolean.toString(1)` fails (V6).
- Large numbers: doubles above 2^53 lose integer precision in both directions (V1).
- Empty-argument calls `al:add()` (O4), 5 arguments to a 4-argument event (E7).
- Save and load: not applicable; Lua state is rebuilt (docs/design/lua.md).
- Thread: the bridge's argument bookkeeping is shared by all callers (E8); this spec only covers the main Lua thread.

## Randomness

None in the bridge. `ZombRand(n)` returns an integer in 0..n-1 and `ZombRand(0)` and `ZombRand(-3)` return 0;
`ZombRand("5")` and `ZombRand()` fail (O4); the draw order is not specified (parity-policy).

## Lua-visible API

`__classmetatables`, `instanceof(obj, name)`, `triggerEvent(name, ...)`, `Events.<name>.Add/Remove`,
`LuaEventManager.AddEvent(name)`, `getmetatable/setmetatable` on Java values, `X.class`, `X.new`, static members
on the class tables, the global functions of the engine, and the debug-only reflection helpers (R1). Class and
method lists are in the API surface list (docs/design/lua.md, class D).

## Harness

`tests/oracle/bridge/` holds the probes (`probes/b01_basics.lua` to `b13_vector.lua`, shared header
`prelude.lua`), the runner `make_probe.sh NAME` (scenario `explore`, not debug mode; `DEBUG=1` for debug mode) and a
README listing what each probe covers. Golden text outputs are copied to `.local/golden/bridge/`. The engine's
future harness (`lua_bridge`) replays the same probes on the Rust bridge with a stand-in object model for
`ArrayList`, `HashMap`, `LinkedList`, `Stack`, `HashSet`, `Math`, `Integer`, `Long`, `Float`, `Double`, `Boolean`,
`Vector2`, `Color`, `IsoDirections`, `Perks` and compares every line except object addresses and log text.
