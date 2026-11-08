-- pzr engine script (written for this project; not game material)
-- Time library (our own code). Written from spec/lua-vm/os-time-date.md (T1 to T13) and the recorded probe lines.
do
  local error, type, tostring, tonumber, pcall, select = error, type, tostring, tonumber, pcall, select
  local floor, ceil, fmod, huge = math.floor, math.ceil, math.fmod, math.huge
  local format = string.format
  -- The machine-zone C functions: only `%c` and the whole-second clock come from them (T2, T10).
  local machine_date, machine_time = os.date, os.time

  ---------------------------------------------------------------------------------------------------------------
  -- Errors. The failure layer adds the Java class to a message when it carries the class as its last word, so every
  -- message raised here ends with the class name (T6, T8).
  local RUNTIME_FAILURE = "java.lang.RuntimeException"
  local CLASS_CAST_FAILURE = "java.lang.ClassCastException"
  local NULL_POINTER_FAILURE = "java.lang.NullPointerException"
  local INDEX_FAILURE = "java.lang.StringIndexOutOfBoundsException"
  local NOT_A_NUMBER_TEXT = "class java.lang.String cannot be cast to class java.lang.Double "
    .. "(java.lang.String and java.lang.Double are in module java.base of loader 'bootstrap')"
  local MISSING_NUMBER_TEXT = 'Cannot invoke "java.lang.Double.doubleValue()" because "o" is null'
  local EMPTY_FORMAT_TEXT = "Index 0 out of bounds for length 0"

  local function fail(message, failure_class)
    error(message .. " " .. failure_class, 0)
  end

  local function fail_missing_argument(function_name)
    fail("missing argument #1 to '" .. function_name .. "'", RUNTIME_FAILURE)
  end

  ---------------------------------------------------------------------------------------------------------------
  -- Number conversions.
  local INT32_MAX, INT32_MIN = 2147483647, -2147483648
  local TWO_POW_63 = 2 ^ 63

  -- A 32-bit integer the way a double-to-int cast makes it: fraction dropped toward zero, out-of-range values saturate,
  -- not-a-number is 0 (T6).
  local function to_int32(value)
    if value ~= value then return 0 end
    if value >= INT32_MAX then return INT32_MAX end
    if value <= INT32_MIN then return INT32_MIN end
    if value >= 0 then return floor(value) end
    return ceil(value) + 0
  end

  -- Milliseconds as a 64-bit cast of `seconds * 1000`: toward zero, saturating (T8). The largest value is not a double,
  -- so a saturated maximum is reported as 2^63 and read back by `split_milliseconds`.
  local function to_int64_milliseconds(seconds)
    local milliseconds = seconds * 1000
    if milliseconds ~= milliseconds then return 0 end
    if milliseconds >= TWO_POW_63 then return TWO_POW_63 end
    if milliseconds <= -TWO_POW_63 then return -TWO_POW_63 end
    if milliseconds >= 0 then return floor(milliseconds) end
    return ceil(milliseconds) + 0
  end

  ---------------------------------------------------------------------------------------------------------------
  -- Calendars. Days are counted from 1970-01-01; months are 1 to 12 here. Both calendars count March as the first
  -- month of their working year, so the leap day is the last day of it.
  local MS_PER_DAY = 86400000
  local MS_PER_HOUR, MS_PER_MINUTE, MS_PER_SECOND = 3600000, 60000, 1000
  local GREGORIAN_DAY_OFFSET = 719468 -- days from 0000-03-01 (Gregorian) to 1970-01-01
  local JULIAN_DAY_OFFSET = 719470 -- the same for the Julian calendar
  local DAYS_PER_GREGORIAN_CYCLE, DAYS_PER_JULIAN_CYCLE = 146097, 1461 -- 400 and 4 years
  local CUTOVER_YEAR = 1582 -- Julian dates up to 1582-10-04 are followed by Gregorian 1582-10-15 (T5)

  local function days_before_month(march_month) return floor((153 * march_month + 2) / 5) end

  -- Working month (0 = March) and day of month for a day number within the March-based year.
  local function month_and_day(day_of_year)
    local march_month = floor((5 * day_of_year + 2) / 153)
    local day = day_of_year - days_before_month(march_month) + 1
    if march_month < 10 then return march_month + 3, day end
    return march_month - 9, day
  end

  local function march_based(year, month)
    if month <= 2 then return year - 1, month + 9 end
    return year, month - 3
  end

  local function gregorian_days(year, month, day)
    local shifted_year, march_month = march_based(year, month)
    local cycle = floor(shifted_year / 400)
    local year_of_cycle = shifted_year - cycle * 400
    local day_of_year = days_before_month(march_month) + day - 1
    local day_of_cycle = year_of_cycle * 365 + floor(year_of_cycle / 4) - floor(year_of_cycle / 100) + day_of_year
    return cycle * DAYS_PER_GREGORIAN_CYCLE + day_of_cycle - GREGORIAN_DAY_OFFSET
  end

  local function julian_days(year, month, day)
    local shifted_year, march_month = march_based(year, month)
    local cycle = floor(shifted_year / 4)
    local day_of_cycle = (shifted_year - cycle * 4) * 365 + days_before_month(march_month) + day - 1
    return cycle * DAYS_PER_JULIAN_CYCLE + day_of_cycle - JULIAN_DAY_OFFSET
  end

  local function gregorian_date(days)
    local shifted = days + GREGORIAN_DAY_OFFSET
    local cycle = floor(shifted / DAYS_PER_GREGORIAN_CYCLE)
    local day_of_cycle = shifted - cycle * DAYS_PER_GREGORIAN_CYCLE
    local year_of_cycle = floor((day_of_cycle - floor(day_of_cycle / 1460) + floor(day_of_cycle / 36524)
      - floor(day_of_cycle / 146096)) / 365)
    local day_of_year = day_of_cycle - (365 * year_of_cycle + floor(year_of_cycle / 4) - floor(year_of_cycle / 100))
    local month, day = month_and_day(day_of_year)
    local year = year_of_cycle + cycle * 400
    if month <= 2 then year = year + 1 end
    return year, month, day
  end

  local function julian_date(days)
    local shifted = days + JULIAN_DAY_OFFSET
    local cycle = floor(shifted / DAYS_PER_JULIAN_CYCLE)
    local day_of_cycle = shifted - cycle * DAYS_PER_JULIAN_CYCLE
    local year_of_cycle = floor(day_of_cycle / 365)
    if year_of_cycle > 3 then year_of_cycle = 3 end
    local month, day = month_and_day(day_of_cycle - 365 * year_of_cycle)
    local year = year_of_cycle + cycle * 4
    if month <= 2 then year = year + 1 end
    return year, month, day
  end

  local FIRST_GREGORIAN_DAY = gregorian_days(CUTOVER_YEAR, 10, 15)

  -- The day a year-month-day stands for. Years before the cutover year count in the Julian calendar. From the cutover
  -- year on the Gregorian count is tried first and the Julian one is used when that lands before the cutover day, so
  -- 1582-10-05 to 1582-10-14 carry over to 1582-10-15 and later (T4, T5). Days past the end of the month carry over.
  local function days_of_date(year, month, day)
    if year < CUTOVER_YEAR then return julian_days(year, month, day) end
    local gregorian = gregorian_days(year, month, day)
    if gregorian >= FIRST_GREGORIAN_DAY then return gregorian end
    return julian_days(year, month, day)
  end

  local function first_day_of_year(year)
    if year <= CUTOVER_YEAR then return julian_days(year, 1, 1) end
    return gregorian_days(year, 1, 1)
  end

  ---------------------------------------------------------------------------------------------------------------
  -- Milliseconds since the epoch, split into whole days and the part of the day, and back.
  local MAX_MILLISECONDS_DAYS, MAX_MILLISECONDS_OF_DAY = 106751991167, 25975807 -- 2^63 - 1, as days and rest

  local function split_milliseconds(milliseconds)
    if milliseconds >= TWO_POW_63 then return MAX_MILLISECONDS_DAYS, MAX_MILLISECONDS_OF_DAY end
    local rest = fmod(milliseconds, MS_PER_DAY)
    if rest < 0 then rest = rest + MS_PER_DAY end
    return (milliseconds - rest) / MS_PER_DAY, rest
  end

  local MAX_EXACT_DAYS = 100000000 -- below this, days * 86400000 stays under 2^53 and is exact
  local TWO_POW_20, TWO_POW_32, TWO_POW_44, TWO_POW_12 = 2 ^ 20, 2 ^ 32, 2 ^ 44, 2 ^ 12

  local SECONDS_PER_MILLISECOND = 0.001

  -- The 64-bit wrap-around of days * 86400000 + rest, as seconds. Far-away years wrap in the original (T4, T6). The
  -- wrapped count is built in 32-bit halves so that no step passes 2^53; it is rounded to a double once and then
  -- scaled by 0.001, which is the rounding the recorded far years show (2^31 gives ...407, not ...406).
  local function wrapped_seconds(days, rest)
    local high_days = floor(days / TWO_POW_20)
    local low = (days - high_days * TWO_POW_20) * MS_PER_DAY + rest
    local high = high_days * MS_PER_DAY -- counts units of 2^20
    high = high - floor(high / TWO_POW_44) * TWO_POW_44 -- only 44 bits of it survive the wrap
    local top = floor(high / TWO_POW_12)
    local bottom = (high - top * TWO_POW_12) * TWO_POW_20
    local low_top = floor(low / TWO_POW_32)
    bottom = bottom + (low - low_top * TWO_POW_32)
    local carry = floor(bottom / TWO_POW_32)
    bottom = bottom - carry * TWO_POW_32
    top = top + low_top + carry
    top = top - floor(top / TWO_POW_32) * TWO_POW_32
    if top >= TWO_POW_32 / 2 then top = top - TWO_POW_32 end
    return (top * TWO_POW_32 + bottom) * SECONDS_PER_MILLISECOND
  end

  -- The seconds since the epoch of a day number and a millisecond count within it.
  local function seconds_of(days, rest)
    local extra_days = floor(rest / MS_PER_DAY)
    days, rest = days + extra_days, rest - extra_days * MS_PER_DAY
    if days > -MAX_EXACT_DAYS and days < MAX_EXACT_DAYS then return (days * MS_PER_DAY + rest) / MS_PER_SECOND end
    return wrapped_seconds(days, rest)
  end

  ---------------------------------------------------------------------------------------------------------------
  -- Calendar fields of a moment. `year` counts years of the era, so BC dates come out positive (T8).
  local function year_of_era(year)
    if year <= 0 then return 1 - year end
    return year
  end

  local function calendar_fields(milliseconds)
    local days, rest = split_milliseconds(milliseconds)
    local year, month, day
    if days >= FIRST_GREGORIAN_DAY then year, month, day = gregorian_date(days) else year, month, day = julian_date(days) end
    local week_day = days + 4 - floor((days + 4) / 7) * 7 -- 1970-01-01 was a Thursday; Sunday is 0
    local hour = floor(rest / MS_PER_HOUR)
    local minute = floor((rest - hour * MS_PER_HOUR) / MS_PER_MINUTE)
    local second = floor((rest - hour * MS_PER_HOUR - minute * MS_PER_MINUTE) / MS_PER_SECOND)
    return {
      year = year_of_era(year), month = month, day = day,
      hour = hour, min = minute, sec = second,
      milli = rest - hour * MS_PER_HOUR - minute * MS_PER_MINUTE - second * MS_PER_SECOND,
      wday = week_day + 1, -- Sunday is 1 (T11)
      yday = days - first_day_of_year(year), -- counted from 0 (T10, T11)
    }
  end

  ---------------------------------------------------------------------------------------------------------------
  -- os.date conversions (T10).
  local DAY_NAMES = { "Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday" }
  local MONTH_NAMES = {
    "January", "February", "March", "April", "May", "June",
    "July", "August", "September", "October", "November", "December",
  }
  local ABBREVIATION_LENGTH = 3
  local UNSUPPORTED_CONVERSION_TEXT = "null"
  local ZONE_NAME = "UTC" -- `%Z` is always UTC, in every machine zone
  local MACHINE_ZONE_FORMAT = "%a %b %d %H:%M:%S %Z %Y"

  local function two_digits(value) return format("%02d", value) end
  local function hour_of_half_day(f) return f.hour - floor(f.hour / 12) * 12 end

  -- Week numbers. Only one moment was measured (T10: %U 44, %W 44, %V 45 for Tuesday, day 317 of 2023), so these
  -- count whole weeks from the day of the year and the weekday, never below 0 (spec question lua.vm.os.weeks.001).
  local function week_number(f, extra_weeks)
    local weeks = floor((f.yday - f.wday) / 7) + extra_weeks
    if weeks < 0 then return 0 end
    return weeks
  end

  local function machine_zone_text(f, milliseconds)
    local days, rest = split_milliseconds(milliseconds)
    local ok, text = pcall(machine_date, MACHINE_ZONE_FORMAT, days * 86400 + floor(rest / MS_PER_SECOND))
    if ok and text then return text end
    -- A moment the C library cannot show: the same text in UTC.
    return DAY_NAMES[f.wday]:sub(1, ABBREVIATION_LENGTH) .. " " .. MONTH_NAMES[f.month]:sub(1, ABBREVIATION_LENGTH)
      .. format(" %02d %02d:%02d:%02d ", f.day, f.hour, f.min, f.sec) .. ZONE_NAME .. format(" %04d", f.year)
  end

  local conversions = {
    a = function(f) return DAY_NAMES[f.wday]:sub(1, ABBREVIATION_LENGTH) end,
    A = function(f) return DAY_NAMES[f.wday] end,
    b = function(f) return MONTH_NAMES[f.month]:sub(1, ABBREVIATION_LENGTH) end,
    B = function(f) return MONTH_NAMES[f.month] end,
    C = function(f) return two_digits(floor(f.year / 100)) end,
    d = function(f) return two_digits(f.day) end,
    D = function(f) return two_digits(f.month) .. "/" .. two_digits(f.day) .. "/" .. two_digits(f.year - floor(f.year / 100) * 100) end,
    e = function(f) return tostring(f.day) end,
    H = function(f) return two_digits(f.hour) end,
    I = function(f) return two_digits(hour_of_half_day(f)) end,
    j = function(f) return format("%03d", f.yday) end,
    m = function(f) return two_digits(f.month) end,
    M = function(f) return two_digits(f.min) end,
    n = function() return "\n" end,
    p = function(f) if f.hour < 12 then return "AM" end return "PM" end,
    R = function(f) return two_digits(f.hour) .. ":" .. two_digits(f.min) end,
    S = function(f) return two_digits(f.sec) end,
    U = function(f) return two_digits(week_number(f, 0)) end,
    V = function(f) return two_digits(week_number(f, 1)) end,
    w = function(f) return tostring(f.wday - 1) end,
    W = function(f) return two_digits(week_number(f, 0)) end,
    y = function(f) return two_digits(f.year - floor(f.year / 100) * 100) end,
    Y = function(f) return format("%04d", f.year) end,
    Z = function() return ZONE_NAME end,
  }
  conversions.h = conversions.b

  local function expand_format(text, f, milliseconds)
    return (text:gsub("%%(.?)", function(letter)
      if letter == "" then return "%" end -- a lone percent sign at the end stays as it is
      if letter == "c" then return machine_zone_text(f, milliseconds) end
      local convert = conversions[letter]
      if convert then return convert(f) end
      return UNSUPPORTED_CONVERSION_TEXT
    end))
  end

  ---------------------------------------------------------------------------------------------------------------
  -- The clock.
  -- The current time in milliseconds. T2 wants the engine's millisecond clock (`getTimestampMs`); the engine has none
  -- yet, so this gives whole seconds. The only place to change when it does.
  local function now_milliseconds()
    return machine_time() * MS_PER_SECOND
  end

  ---------------------------------------------------------------------------------------------------------------
  -- os.time (T2 to T7)
  local function number_field(table_value, name, required)
    local value = table_value[name]
    if value == nil then
      if required then fail(MISSING_NUMBER_TEXT, NULL_POINTER_FAILURE) end
      return 0
    end
    if type(value) ~= "number" then fail(NOT_A_NUMBER_TEXT, CLASS_CAST_FAILURE) end
    return to_int32(value)
  end

  local function time_of_table(fields)
    local year = number_field(fields, "year", true)
    local month = number_field(fields, "month", true)
    local day = number_field(fields, "day", true)
    local rest = number_field(fields, "hour", false) * MS_PER_HOUR
      + number_field(fields, "min", false) * MS_PER_MINUTE
      + number_field(fields, "sec", false) * MS_PER_SECOND
    local month_from_january = month - 1 -- the calendar counts months from 0; months outside 0 to 11 carry into the year
    local year_carry = floor(month_from_january / 12)
    local days = days_of_date(year + year_carry, month_from_january - year_carry * 12 + 1, day)
    return seconds_of(days, rest)
  end

  function os.time(...)
    if select("#", ...) == 0 then return now_milliseconds() / MS_PER_SECOND end
    local fields = ...
    if fields == nil then fail_missing_argument("time") end
    if type(fields) ~= "table" then
      fail("bad argument #1 to 'time' (table expected, got " .. type(fields) .. ")", RUNTIME_FAILURE)
    end
    return time_of_table(fields)
  end

  ---------------------------------------------------------------------------------------------------------------
  -- os.date (T8 to T12)
  local function moment_argument(moment)
    if moment == nil then return now_milliseconds() end
    local seconds = moment
    if type(moment) == "string" then seconds = tonumber(moment) end
    if type(seconds) ~= "number" then
      fail("bad argument #2 to 'date' (double expected, got nil)", RUNTIME_FAILURE)
    end
    return to_int64_milliseconds(seconds)
  end

  function os.date(...)
    local pattern, moment = ...
    if pattern == nil then fail_missing_argument("date") end
    pattern = tostring(pattern)
    if pattern == "" then fail(EMPTY_FORMAT_TEXT, INDEX_FAILURE) end
    local milliseconds = moment_argument(moment)
    if pattern:sub(1, 1) == "!" then pattern = pattern:sub(2) end -- UTC either way (T9)
    local f = calendar_fields(milliseconds)
    if pattern == "*t" then return f end
    return expand_format(pattern, f, milliseconds)
  end

  function os.difftime(later, earlier) return later - earlier end
end
