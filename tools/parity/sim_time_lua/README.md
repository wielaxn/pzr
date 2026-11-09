# Harness sim_time_lua

The calendar and the night count (spec [calendar-climate](../../../spec/sim/calendar-climate.md) part 1, K1 to K7) through the game's Lua API:
the 466 cases of `tests/sim/cases/time/` against the recorded oracle results (`.local/golden/sim/time_*`, made with
`python3 tools/oracle/sim.py --cases tests/sim/cases/time/<name>.jsonl --id time_<name> --bot`).

Same shape as [sim_body_lua](../sim_body_lua/README.md): the runner Lua is the one the stock server runs (`tests/oracle/sim/runner/`, the
reset modules included), a small driver stands in for the oracle's driver mod, and every step is a call of the Lua API on a `pz-lua-classes` class
backed by a headless engine world. The calls these cases make: `GameTime` (`getYear`, `getMonth`, `getDay`, `getDayPlusOne`, `getHour`, `getTimeOfDay`,
`getNightsSurvived`, `getWorldAgeHours`, `getMinutesPerDay`, `update`, `init`, `getCalender`, and the setters and start fields the reset module
uses), `SandboxOptions:applySettings` and the clock's calendar object (`get`). The clock and its date are the climate plugin's clock; the month
lengths, leap years, calendar fields and start-option tables are `pz_core::calendar`.

A case that asks for `setup.multiplier` is run with the multiplier the oracle recorded as in force (the result's `m`: the stock server gets within
a float step of the asked value), because a hundred days of hourly updates read that step in the hour (`time.long.hourly.100days`).

```
python3 tools/parity.py run sim_time_lua
```

Not here: the climate manager and the temperature cases (`tests/sim/cases/temperature/`) need `getClimateManager()`, which is not built; they have no
Lua-path harness yet. The runner's `reset_calendar.lua` and `reset_climate.lua` do nothing until a case uses the calendar or the climate manager.
