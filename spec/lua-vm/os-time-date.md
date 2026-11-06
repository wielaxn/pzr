# `os.time`, `os.date` and the other `os` members

Ledger ids: lua.vm.os.members.001, lua.vm.os.time.001, lua.vm.os.date.001          Tier: exact
Pinned build: 42.22 (research-lock.json)
Provenance: spec/PROVENANCE.md, entry "spec/lua-vm/os-time-date.md"

## Behaviour

`os` has three members: `time`, `date` and `difftime`. `os.time{...}` and `os.date(format, t)` work in UTC, whatever zone the machine is set to,
with one exception: the conversion `%c`, which is printed in the machine's zone. The calendar is the Java calendar (Julian rules before
15 October 1582, Gregorian after; lenient, so out-of-range fields carry over). This closes the open question "does the game read the table as
UTC or the machine zone": UTC.

## Inputs

A table with `year`, `month`, `day` and optional `hour`, `min`, `sec` (all numbers); a format string and a time in seconds.

## Outputs

Seconds since 1970-01-01 00:00:00 UTC as a number, or text, or a table.

## Rules

Measured by probe `o01_time` (tests/oracle/lua_vm/probes/o01_time.lua; 76 `os.time` cases, 136 `os.date` cases) run three times on the stock
server with `TZ=UTC`, `TZ=America/New_York` and `TZ=Australia/Adelaide` set in the server's environment only. Expected lines for the UTC run:
[expected/os-time-date.tsv](expected/os-time-date.tsv). Java reference computed with the oracle's JRE (a lenient UTC calendar).

- T1. Members of `os`: `date`, `difftime`, `time`. Absent: `clock`, `getenv`, `exit`, `remove`, `rename`, `tmpname`, `setlocale`, `execute`. (Engine
  functions `getTimestamp()` and `getTimestampMs()` return whole seconds and milliseconds of the clock.)
- T2. `os.time()` without argument returns the current time in seconds with a millisecond fraction, a double such as `1.793852134323E9`
  (not rounded to whole seconds), the same in every zone.
- T3. `os.time(t)` read the table as UTC. All 76 cases gave the same value in the UTC, New York and Adelaide runs, including the New York
  spring-forward gap time (2021-03-14 02:30 is 1615689000) and the repeated autumn hour (2021-11-07 01:30 is 1636248600), and `isdst = true/false`
  makes no difference. `{year = 2000, month = 1, day = 1}` and `{..., hour = 0}` are both 946684800 (a missing `hour`, `min`, `sec` is 0; stock Lua uses 12).
- T4. The value is the lenient Java calendar `year, month - 1, day, hour, min, sec` in UTC, in seconds, rounded down to a whole number except for results
  beyond about 2^52 where the double rounding shows (33 of 35 cases equal the calendar's seconds exactly; the two others, years 2^31 and 1e15, differ by one
  in the last digit of a 16-digit negative number: the game gives -6.019000092841407E15, a plain division gives ...406). Carry-over cases (all equal
  to the calendar): month 13 is January of the next year (1640995200 for 2021), month 0 is December of the year before, month -1 November, month 25 January two
  years on; day 0 is the last day of the previous month, day -1 the day before it, day 32 of January is 1 February, day 366 of 2021 is 1 January 2022, 30 February
  2021 is 2 March, 29 February 1900 is 1 March 1900; hour 24 is midnight of the next day, hour -1 the previous 23:00; minute 1440 is the next day; second -1 is the
  previous second, second 86400 is the next day, second 1e9 is 1e9 seconds on.
- T5. Before 15 October 1582 the Julian calendar applies: 1000-01-01 is -30609792000 (5 days later than a Gregorian proleptic count would give), year 0
  is -62167392000, year -1 is -62198928000 (the proleptic Gregorian values are 5, -2 and -2 days away); 1900, 1960, 2000 and later agree with the Gregorian calendar.
  Probe `n01_format` (inside `z01_batch`) confirms the cutover: 1582-10-04 is -12219379200, 1582-10-05 and 1582-10-15 are both -12219292800 (the ten days that do not exist carry over), 1500-03-01 is -14825808000, year 1 is -62135769600, all equal to the Java calendar; `os.date("%Y-%m-%d", -62135769600)` prints `1-01-01` (the year is not padded) and `os.date("%Y-%m-%d", -62167219200)` prints `1-01-03` (Julian date).
- T6. Field conversion: each field is cut to a 32-bit integer like a Java cast of a double (fraction dropped toward zero, values beyond the 32-bit range saturate,
  NaN is 0): `year = 2020.9` is 2020, `month = 1.9` is 1, `day = 1.5` is 1, `hour = 0.5` is 0, `sec = 1.9` is 1; `month = NaN` acts as month 0 (2019-12-01); `day = inf` acts as
  2147483647. A **string field raises an error even when it looks like a number** (`year = "2020"`: a Java class-cast message,
  `class java.lang.String cannot be cast to class java.lang.Double ...`); a missing `year`, `month` or `day` raises a null-pointer message
  (`Cannot invoke "java.lang.Double.doubleValue()" because "o" is null`); an empty table does too. `os.time(nil)` raises `missing argument #1 to 'time'`. Huge years wrap:
  `year = 1e9` gives -5.336598314638303E15 (the calendar's own overflow; equal to the Java calendar).
- T7. `os.time(t)` does not change `t`: after `os.time{year = 2021, month = 13, day = 32, hour = 25, min = 61, sec = 61}` the fields are still 2021, 13, 32, 25, 61, 61 and
  `wday`, `yday`, `isdst` are still nil. The result was 1643767321.
- T8. `os.date(format, t)`: `t` defaults to now; it is converted like a Java cast to milliseconds (`t * 1000` cut to a 64-bit integer, saturating), so `2.9` and `1.5` give
  whole seconds 2 and 1, `-0.5` gives `1969-12-31 23:59:59` (the time is cut to milliseconds and the second is rounded down), `1e300` gives `292278994-08-17 07:12:55` and `-1e18` the year `292269055`
  (year of an era, positive); a numeric string `"1700000000"` is accepted; a non-numeric string or a table raises `bad argument #2 to 'date' (double expected, got nil)`;
  `os.date(nil, 0)` raises `missing argument #1 to 'date'`; `os.date("")` raises a string-index error (`Index 0 out of bounds for length 0`).
- T9. The leading `!` of the format is ignored: `"!%c"`, `"!*t"` and `"!%Y"` give the same as without it (UTC fields are used either way; only `%c` follows the machine zone).
- T10. Conversions, measured for the time 1700000000 (2023-11-14 22:13:20 UTC, a Tuesday), identical in all three zones unless noted:
  `%a` Tue, `%A` Tuesday, `%b` and `%h` Nov, `%B` November, `%d` 14 (two digits), `%e` 14, `%H` 22, `%I` 10 (hour of the half day 0 to 11: noon and midnight give 00),
  `%j` 317 (day of the year counted from 0, not 1), `%m` 11, `%M` 13, `%p` PM (AM at midnight, PM at noon), `%S` 20, `%U` 44, `%W` 44, `%V` 45, `%w` 2 (Sunday 0),
  `%y` 23, `%Y` 2023 (4 or more digits), `%C` 20, `%D` 11/14/23, `%R` 22:13, `%n` a line feed, `%Z` UTC (always UTC, also under the other zones),
  `%c` the Java date text `Tue Nov 14 22:13:20 UTC 2023` printed **in the machine zone**: New York run `Tue Nov 14 17:13:20 EST 2023`,
  Adelaide run `Wed Nov 15 08:43:20 ACDT 2023` (the zone abbreviation and daylight saving follow the instant: time 0 gives `Wed Dec 31 19:00:00 EST 1969` and
  `Thu Jan 01 09:30:00 ACST 1970`).
  Not supported, the conversion gives the text `null`: `%x %X %z %% %F %T %s %u %G %g %t %k %l %E %Q`; `%Ec` gives `nullc`, `%Od` gives `nulld`. A format without `%` is returned unchanged.
- T11. `os.date("*t", t)` (and `"!*t"`) returns a table with exactly the fields `day`, `hour`, `milli`, `min`, `month`, `sec`, `wday` (Sunday is 1), `yday` (from 0) and `year`;
  no `isdst`. `milli` is the millisecond part (0 for a whole-second time). `os.time(os.date("*t", T)) == T` for T = 1700000000 and 1636265400 in all zones.
- T12. `os.date("%Y-%m-%d %H:%M:%S", t)` is exact for the 22 times tried (0, 1, 86399, 86400, 951782400, 1e9, 1234567890, 1577836800, 1615705200, 1636265400, 1700000000,
  2^31 - 1, 2^31, 4102444800, -1, -86400, -2208988800, 253402300799, 253402300800, 1.5, 1e12, 1e14, 2^53, 1e300); years above 9999 print all their digits (`10000-01-01`, `33658-09-27`).
- T13. `os.difftime(a, b)` is `a - b` (`difftime(5, 3)` is 2, `difftime(3, 5)` is -2); with one argument it raises `missing argument #2 to 'difftime'`.

## Quirks

`%c` in the machine zone and `%j` from 0 are the visible oddities; `os.time()` with a fraction. Registry rows `Q102` (`%c` zone), `Q103` (`os.date` unsupported conversions print `null`).

## Ranges and edge cases

Not observable: another zone's `%c` text for zones the oracle machine's JRE does not know; whether the Julian rule is applied by a different JRE.

## Randomness

None.

## Lua-visible API

`os.time`, `os.date`, `os.difftime`, `getTimestamp`, `getTimestampMs`.

## Harness

`python3 tests/oracle/lua_vm/run.py o01_time --tz UTC --tag utc` (also `--tz America/New_York --tag ny`, `--tz Australia/Adelaide --tag adl`); compare the three outputs.
