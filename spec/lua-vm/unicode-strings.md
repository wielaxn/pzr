# Lua strings are sequences of UTF-16 code units

Ledger ids: lua.vm.string.units.001, lua.vm.string.lexer-text.001, lua.vm.string.case.001, lua.vm.string.classes.001,
lua.vm.string.io.001          Tier: exact
Pinned build: 42.22 (research-lock.json)
Provenance: spec/PROVENANCE.md, entry "spec/lua-vm/unicode-strings.md"

## Behaviour

A Lua string in the game is a sequence of UTF-16 code units (16-bit values, 0 to 65535), not a sequence of bytes. `#s`,
`string.len`, `string.sub`, `string.byte`, `string.char`, pattern positions, `%s` width and precision all count and index
code units. A character outside the Basic Multilingual Plane is two units (a high unit 55296 to 56319 followed by a low unit
56320 to 57343) and the string library does not treat the pair as one character, except in rule U6 (`reverse`) and in the case conversion of rule U11. Lone
surrogate units are legal string contents and survive concatenation, comparison and table keys.

Text enters Lua in four ways: a string literal in Lua source (the lexer converts it, rules U20 to U26), the file reader
(`getFileReader`, rules U30 to U32), the engine (a Java string is already a sequence of units and arrives unchanged), and
`string.char` (rule U2). Text leaves through `print` and the log, the file writer and the oracle's own output (rules U33, U34).

All of this was measured on the stock dedicated server with probes written for this project (`tests/oracle/lua_vm/probes/u01`
to `u08`, run by `tests/oracle/lua_vm/run.py`), with the JRE that ships in the oracle install used to compute reference
values (`tests/oracle/lua_vm/java/Ref.java`). The earlier battery probes `#"\195\169"`, `string.byte` of the same,
`string.char(256)` and `string.upper` of a non-ASCII text are explained by rules U1, U2, U3, U20 and U40.

## Inputs

Strings, string library arguments, source text given to `loadstring`, files read with `getFileReader`.

## Outputs

Strings of units, numbers, or errors. Expected tables that a test can check are under `spec/lua-vm/expected/`
(`string-upper.tsv`, `string-lower.tsv`, `string-classes.tsv`).

## Rules

The probe names are `tests/oracle/lua_vm/probes/<file>.lua`; "u03" means `u03_strlib`. Counts are measured cases.

### Length, indexing, byte and char (u03: 15 `sub` cases, 24 `byte` cases; the two strings used have units 97, 233, 8364, 55357, 56832, 122)

- U1. `#s` is the number of code units. `#"é"` built from unit 233 is 1; a 4-byte UTF-8 character (the emoji pair 55357, 56832) is 2.
  `string.len(s)` and `s:len()` agree. A NUL unit (0) is an ordinary unit: `#("a" .. string.char(0) .. "b")` is 3.
- U2. `string.char(n1, ...)` makes one unit per argument. Each argument is converted like a Java `(char)(int)` cast of the number: the
  fraction is cut toward zero, a value beyond the 32-bit signed range saturates (2147483648 and larger give unit 65535; -2147483649
  and smaller give unit 0), NaN gives 0, then the low 16 bits are kept. Examples (49 cases measured): 0 gives 0; 255 gives 255; 256 gives
  256; 8364 gives 8364; 65535 gives 65535; 65536 gives 0; 65537 gives 1; 131073 gives 1; -1 gives 65535; -2 gives 65534; -65536 gives
  0; 65.9 gives 65; 233.7 gives 233; -0.5 gives 0; -1.5 gives 65535; 2^31 and 1e10 and `math.huge` give 65535; -2^31 and -1e10 and
  `-math.huge` give 0; NaN gives 0. A numeric string argument (`"65"`) is accepted; a non-numeric string or a boolean raises an error
  (text begins with the Java exception name, then `bad argument #1 to 'char' (double expected, got nil)`); `nil` raises
  `missing argument #1 to 'char'`; no arguments give the empty string. The result is never a UTF-8 encoding.
- U3. `string.byte(s, i, j)` returns the unit values of positions i to j (default i = 1, j = i). Negative positions count from the end;
  positions outside 1 to #s are dropped; with nothing in range it returns no value (not nil). `string.byte(MIX, 4, 5)` on a pair returns the
  two units separately. The values can be 0 to 65535.
- U4. `string.sub(s, i, j)` follows the Lua 5.1 index rules on units (negative from the end, clamped, empty when i > j). It can cut
  a surrogate pair in half: the result is then a string with a lone surrogate.
- U5. `string.rep(s, n)` repeats s n times, n cut toward zero; n of 0 or less gives the empty string; a third argument (separator) is
  ignored; a numeric string count raises an error (a Java cast message).
- U6. `string.reverse` reverses by character, as the JRE's `StringBuilder.reverse` does: a valid surrogate pair (high unit then low unit) keeps its
  order while the characters around it are reversed (`a`, é, €, pair, `z` becomes `z`, pair, €, é, `a`). Lone surrogates are reversed like
  other units, and a reversed order low-then-high comes out as the pair high-then-low (it becomes a valid pair). 19 cases (probe `u09_reverse`)
  equal the JRE result unit for unit: (H,L) gives (H,L); (L,H) gives (H,L); (H,H,L) gives (H,L,H); (H,L,L) gives (L,H,L); (H,L,H,L) gives (H,L,H,L);
  (L,H,L,H) gives (H,H,L,L); (H,a,L) gives (L,a,H); (a,H,L,b) gives (b,H,L,a); (a,L,H,b) gives (b,H,L,a).
- U7. `..`, `table.concat`, `tostring(s)` and string equality are unit-wise; two strings are equal exactly when their units are equal,
  however they were built (`string.char(233)` equals the escape `"\195\169"`). String table keys follow equality.

### Comparison and sorting (u03)

- U8. `<`, `<=`, `>` and `>=` on strings compare unit values from the start (Java's `compareTo`), a shorter string that is a prefix of
  a longer one is smaller. A pair (units 55357, 56832, U+1F600) is therefore smaller than the single unit 65535 (U+FFFF), and a lone
  high surrogate is smaller than unit 57344. `"Z" < "a"`, `"a" < "é"`, NUL (0) is smaller than every other unit and `"a" .. NUL ~= "a"`.
  `table.sort` uses the same order: the measured sort of {pair, 65535, 8364, 233, "z", "A", 57344, 55296, "", NUL} came back
  "", NUL, "A", "z", é, €, 55296, pair, 57344, 65535.
- U9. No other comparison or sort rule treats a pair as one character: order is by unit value everywhere.

### Case conversion (u03: all 65,536 single units, plus context cases)

- U10. `string.upper(s)` and `string.lower(s)` convert the whole string with the full Unicode case mappings of the JRE (Java's
  `String.toUpperCase` and `toLowerCase`, which the oracle's own JRE reproduces exactly: 0 differences over all 65,536 units, both
  directions, against that JRE with the root locale and with the default locale en_US). The results of the single-unit strings that
  change are in `expected/string-upper.tsv` (1,168 one-unit results and 102 results of 2 or 3 units) and `expected/string-lower.tsv`
  (1,177 and 1). Consequences a script can see: the length can change (`upper("ß")` is "SS", length 2; `upper(string.char(64257))`
  is "FI"; `lower` of unit 304 (İ) is the 2 units 105, 775); `upper` of unit 181 (µ) is 924; `upper` of 305 (ı) is 73 and `lower` of
  73 is 105 (no Turkish rules: the oracle machine's locale is en_US; the behaviour under a Turkish locale was not observable).
- U11. Context rules are applied: `lower` of the 2 units 913, 931 (ΑΣ) ends in a final sigma (962) while `lower` of unit 931 alone is
  963. Supplementary letters change because case conversion looks at pairs: `upper` of (55297, 56360) is (55297, 56320) and `lower`
  of (55297, 56320) is (55297, 56360) (Deseret). A non-letter is unchanged.
- U12. NUL: `string.find(s, NUL)` finds a NUL unit (position 2 in `"a" .. NUL .. "b"`), also with plain mode and `%z`; `string.gsub(s, NUL, "-")` with the pattern
  being exactly one NUL behaves like the empty pattern (it matched 4 times on a 3-unit string and gave `-a-` NUL `-b-`); `upper`, `#`, `format("%s")`, `..` keep NULs.

### Searching and patterns (u03, u04)

- U13. `string.find(s, plain, init, true)` and the pattern forms return positions in units. `find(MIX, EMOJI, 1, true)` returns 4, 5;
  `find(MIX, lowUnit, 1, true)` returns 5, 5 (a half of a pair can be found). Initial positions follow the Lua 5.1 rules.
- U14. In a pattern, `.` matches exactly one unit of any value (0 to 65535; 65,536 of 65,536 matched). `(.)` captures and `()`
  position captures are per unit, so `gmatch(s, ".")` over a pair yields the two units separately. A set `[x-y]` compares unit
  values (`[é-€]` matches units 233 to 8364). `[^a]` matches any other unit. `%z` matches NUL only. The literal letter `g` follows
  `%g` (there is no `%g` class: `%g` matches the unit 103 only).
- U15. Character classes on a one-unit string (all 65,536 units tested for each class; the ranges are in `expected/string-classes.tsv`):
  `%l` matches the units with the Unicode Lowercase property, `%u` those with the Uppercase property (both as the JRE defines them:
  628 and 611 range pieces, 1,642 and 1,174 units), `%a` is `%l` or `%u` exactly (2,816 units; it does not include other
  letters such as CJK, Hebrew, Arabic or titlecase letters like unit 453), `%d` is the Unicode decimal digits (370 units in 37 runs,
  e.g. 1632 to 1641 Arabic-Indic and 65296 to 65305 fullwidth), `%w` is `%a` or `%d` exactly (3,186 units). `%s` is units 9 to 13
  and 32 only (not 160, not 8195), `%p` is ASCII punctuation only (33 to 47, 58 to 64, 91 to 96, 123 to 126; the euro sign 8364 is not
  `%p`), `%c` is 0 to 31 and 127 only (not 133), `%x` is `0-9A-Fa-f` only (not the fullwidth letters). The capital forms
  (`%A`, `%D`, `%S`, `%W`) match exactly the units the lower forms do not, and `[%a]`, `[^%a]`, `[%w_]` follow the classes. A
  surrogate unit is in no class, so characters outside the BMP never match `%a`, `%l`, `%u`.
- U16. `string.gsub` with a string, table or function replacement works per unit and returns the count of matches; a replacement string can
  contain any units (`gsub("banana", "a", "€")`); with an empty pattern the replacement is inserted before every unit and at the end (3
  matches on 2 units). `gsub(MIX, pair, "E")` replaces a whole pair given as a two-unit pattern (1 match). A table replacement is indexed
  by the matched unit string.
- U17. `string.format("%s", s)` is unit-wise: width pads by units (`%5s` of one unit gives 4 spaces and the unit; `%-5s` pads on the
  right), precision cuts by units and can leave a lone surrogate (`%.1s` of a pair is the high unit). `%c` takes the same conversion as
  `string.char` (233 gives unit 233, 8364 gives 8364, 65536 gives 0, -1 gives 65535) and `%5c` pads to width 5. `%q` wraps in
  double quotes and writes a unit above 127 raw (`"` + € + `"`), NUL raw, a carriage return as `\r` and a line feed as a backslash
  followed by a real line feed. `%d` of a string raises an error.
- U18. `tonumber` trims only the ASCII white space 9 to 13 and 32 around a number, and also accepts trailing NUL units (`"12" .. NUL` is 12):
  `tonumber(NBSP .. "12")` and `tonumber(EM_SPACE .. "12")` are nil, `tonumber(ARABIC_DIGITS)` and fullwidth digits are nil, `tonumber("12" ..
  "€")` is nil.

### Source text in a string literal (u01, u02, u05, u06; 147,739 byte sequences, 2,016 single characters)

- U20. When the lexer reads a quoted string or a long bracket string, it takes each source character (a UTF-16 unit of the text given to
  `loadstring`, or read from a file) and keeps only its low 8 bits as a byte; a decimal escape `\ddd` also makes one byte (ddd up to 255;
  above 255 is a compile error "escape sequence too large"). The bytes of the whole literal are then decoded as UTF-8 into units. So
  `"\195\169"` is the one unit 233, `"\226\130\172"` is the one unit 8364, `"\240\159\152\128"` is the pair (55357, 56832), and `"\233"`
  (one byte, invalid as UTF-8) is the unit 65533. A raw `é` typed in a Lua file is the character U+00E9, whose low 8 bits are the byte 233,
  so it becomes the unit 65533, not 233: **raw non-ASCII text in a Lua source file does not survive** (measured on a mod file loaded by the
  game itself, `ZzrUni.lua`: `é` gave `[65533]`, `€` gave `[65533]`, the emoji gave `[61, 0]`, and `"aé€😀z"` gave `[97, 65533, 61, 0, 122]`,
  exactly the narrowing rule). Authors must write non-ASCII text with decimal escapes of its UTF-8 bytes.
- U21. The UTF-8 decoding in U20 is the JRE's own: valid sequences (1 to 4 bytes) give the unit or pair; an invalid byte or incomplete or
  over-long sequence gives U+FFFD (65533) for each maximal invalid part, with this measured table over all 256 one-byte values, all 65,536
  two-byte sequences, all 3-byte sequences with a lead of 224 to 239, any second byte and 11 chosen third bytes, and all 4-byte sequences with a
  lead of 240 to 248, any second byte and 16 chosen tails (147,712 sequences) plus 27 chosen longer runs: identical to the JRE's decoder in every
  case (0 differences). The practical rules: bytes 128 to 191 alone, 192, 193, 245 to 255 each give one 65533; a lead byte followed by a byte
  that cannot continue it gives 65533 for the lead alone and the next byte starts afresh (`195, 65` gives 65533, 65; `226, 130, 65`
  gives 65533, 65; `240, 159, 152, 65` gives 65533, 65); `192, 128` gives two 65533; `224, 128, 128` gives three; `244, 144, 128, 128`
  (beyond U+10FFFF) gives four; an encoded surrogate (`237, 160..191`) is the one exception to the usual "one replacement per rejected
  prefix" practice: the lead 237 and the byte 160 to 191 after it give ONE 65533 together, and a continuation byte 128 to 191 after that
  is swallowed too (so `237, 160, 128` is one 65533, `237, 160, 65` is 65533, 65). `0` is the unit 0.
- U22. A source character of 256 or more inside a literal is first cut to its low 8 bits (`€` as the character 8364 becomes the byte 172),
  with one exception: a lone surrogate character (a high surrogate not followed by a low one, or a low surrogate not preceded by a high) becomes
  `?` (63) before anything else. A valid pair becomes two bytes, one per unit (55357, 56832 gives bytes 61, 0 and the units 61, 0). Verified over
  1,765 sampled characters and the combinations high-low, low-high, high-high-low, high-low-low, a-high-b.
- U23. Escapes: `\n \r \t \a \b \f \v \\ \" \'` and a backslash before a real line feed or carriage return (gives a line feed) work as in Lua 5.1;
  `\x41` gives the three characters `x41`; `A` gives `u0041`; an unknown escape such as `\q` gives the letter (`q`); `\z` gives `z`
  (there is no skipping); `\0651` is 65 followed by `1`; a decimal escape of three digits above 255 is a compile error.
- U24. In a long string `[[...]]`, a carriage return, a line feed, `\r\n` and `\n\r` each become one line feed, and a line break straight after
  the opening brackets is skipped (as Lua 5.1). A raw line feed or carriage return inside a quoted string is a compile error ("unfinished string").
- U25. Outside strings and comments: the source characters 128 to 255 are "unexpected symbol" errors (or "unexpected symbol near" the character);
  an identifier cannot contain them (`local é = 5` is a compile error). A source character of 256 or more outside a string or comment is an error
  whose text, for values above 287, is the Java message `Index N out of bounds for length 31` with N = character - 257; the characters 256 to 286
  give the usual "unexpected symbol near" with the name of the Lua keyword or operator whose token number equals the character (the lexer
  keeps token numbers and characters in one number space; 257 is `and` and so on), and **the character 287 ends the source text**: `"return 1" ..
  string.char(287) .. "rubbish"` compiles and returns 1. Comments (`--` and `--[[ ]]`) may contain any character. A byte order mark
  (U+FEFF, or the three characters 239, 187, 191) before code is a compile error.
- U26. A **mod Lua file that begins with a UTF-8 byte order mark is not loaded**: the game logs `SEVERE: Error found in LUA file: <path>`,
  followed by an error of the form `Index 65022 out of bounds for length 31` (rule U25: the BOM character 65279 - 257 = 65022), and carries on loading the
  other files. A file with CRLF line ends loads (a long string in it contains a single line feed). Measured with a scratch mod (`ZzrBom.lua`,
  `ZzrCrlf.lua`; the mod directory is built by `tests/oracle/lua_vm/mkmod.py`).

### The file reader and writer (u01, u03)

- U30. `getFileReader(name, createIfMissing)` decodes the file as UTF-8, one character per code point (a supplementary character is a pair), and
  replaces each invalid or incomplete sequence by U+FFFD. Measured on lines placed in the file: valid 2, 3 and 4 byte characters gave 233; 8364;
  55357, 56832; a lone byte 233 gave 65533; a truncated 2-byte lead gave 65533; an incomplete 3-byte prefix `226, 130` gave one 65533; `192, 128`
  gave two; `237, 160, 128` gave one; `244, 144, 128, 128` gave four; `255, 254` gave two. A byte order mark inside the file is returned as the
  character 65279 (it is not removed).
- U31. `readLine` ends a line at a line feed, a carriage return or a carriage return plus line feed; the terminator is not part of the line. A lone
  carriage return splits a line.
- U32. Text is always read by the game as UTF-8; there is no other encoding choice for Lua-visible readers (not measured for the other readers).
- U33. `getFileWriter(name, create, append)` followed by `write` writes UTF-8: units 97, 233, 8364, (55357, 56832), 122 are written as the bytes
  `61 C3A9 E282AC F09F9880 7A`; a pair is written as one 4-byte character; a **lone surrogate is written as the byte `?` (63)** and reads back as 63;
  NUL is a zero byte. `print` writes its text to the server log in UTF-8 in the same way.
- U34. The oracle's own JSON output (`out`) carries non-ASCII text as UTF-8 characters; the probe runner therefore prints codes, not text.

### Engine text

- U40. Strings produced by the engine (translation text, names, `tostring` of objects) are Java strings and arrive as the same units. Translation
  text could not be sampled: on the dedicated server `getText(key)` returns the key itself for all 29 languages offered by
  `Translator.getAvailableLanguage()` (the translation files are not loaded on a server), so there was no non-ASCII engine text to measure.
  `Translator.setLanguage` exists. Not observable on this oracle: how the client decodes translation files (the files are read by the client).

## Quirks

Raw non-ASCII source text becoming U+FFFD (U20), a file starting with a byte order mark not loading (U26), `%a` limited to cased letters (U15),
and lone surrogates written as `?` (U33) are original behaviours that look like defects. Registry rows are in `docs/parity/fixes.md`
as `Q095` to `Q098`.

## Ranges and edge cases

Empty string: `#""` is 0, `byte("")` returns nothing, `reverse("")` is empty. A string of 65,535 or more units was not tested. `string.char()` with no
argument is the empty string.

## Randomness

None.

## Lua-visible API

`string.len/sub/byte/char/upper/lower/reverse/rep/find/match/gmatch/gsub/format`, `tonumber`, `getFileReader`, `getFileWriter`, `loadstring`.

## Harness

`tests/oracle/lua_vm/run.py NAME` with the probes `u01_reader` (lexer and reader), `u02_modfile` (mod file text; needs the scratch mod made by
`mkmod.py`), `u03_strlib` (library), `u04_classes` (classes), `u05_lexer` (the 147,739 byte sequences and 2,016 characters), `u06_surrogate_src`
(lone surrogates and token numbers), `u07_modfile2` (BOM, CRLF), `u08_engine_text`. Reference values: `java Ref classes|case|utf8` run on the oracle JRE.
