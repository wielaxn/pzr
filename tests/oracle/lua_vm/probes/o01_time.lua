-- os.time, os.date, os.clock and friends; run under TZ=UTC and TZ=America/New_York (and others) to see which zone is used
local names = {}
for k in pairs(os) do names[#names + 1] = k end
table.sort(names)
out("OS MEMBERS " .. table.concat(names, ","))
local function tt(label, t)
    local ok, r = pcall(os.time, t)
    out("TIME " .. label .. " => " .. (ok and tostring(r) or ("ERR " .. tostring(r))))
end
local function tb(y, m, d, h, mi, s, dst) return { year = y, month = m, day = d, hour = h, min = mi, sec = s, isdst = dst } end
tt("2000-01-01 00:00:00", tb(2000, 1, 1, 0, 0, 0))
tt("2000-01-01 (no hour)", { year = 2000, month = 1, day = 1 })
tt("2000-01-01 hour only", { year = 2000, month = 1, day = 1, hour = 0 })
tt("1970-01-01 00:00:00", tb(1970, 1, 1, 0, 0, 0))
tt("1970-01-02 00:00:00", tb(1970, 1, 2, 0, 0, 0))
tt("1969-12-31 23:59:59", tb(1969, 12, 31, 23, 59, 59))
tt("1960-06-15 12:00:00", tb(1960, 6, 15, 12, 0, 0))
tt("1900-01-01 00:00:00", tb(1900, 1, 1, 0, 0, 0))
tt("1000-01-01", tb(1000, 1, 1, 0, 0, 0))
tt("0-01-01", tb(0, 1, 1, 0, 0, 0))
tt("2020-06-15 12:30:45", tb(2020, 6, 15, 12, 30, 45))
tt("2020-12-15 12:30:45", tb(2020, 12, 15, 12, 30, 45))
tt("2020-06-15 12:30:45 isdst=true", tb(2020, 6, 15, 12, 30, 45, true))
tt("2020-06-15 12:30:45 isdst=false", tb(2020, 6, 15, 12, 30, 45, false))
tt("2020-12-15 12:30:45 isdst=true", tb(2020, 12, 15, 12, 30, 45, true))
tt("2020-12-15 12:30:45 isdst=false", tb(2020, 12, 15, 12, 30, 45, false))
tt("2021-03-14 02:30 (gap, New York)", tb(2021, 3, 14, 2, 30, 0))
tt("2021-03-14 01:59:59", tb(2021, 3, 14, 1, 59, 59))
tt("2021-03-14 03:00:00", tb(2021, 3, 14, 3, 0, 0))
tt("2021-11-07 01:30 (twice, New York)", tb(2021, 11, 7, 1, 30, 0))
tt("2021-11-07 01:30 isdst=true", tb(2021, 11, 7, 1, 30, 0, true))
tt("2021-11-07 01:30 isdst=false", tb(2021, 11, 7, 1, 30, 0, false))
tt("2021-04-04 02:30 (Adelaide fall back)", tb(2021, 4, 4, 2, 30, 0))
tt("2021-10-03 02:30 (Adelaide gap)", tb(2021, 10, 3, 2, 30, 0))
tt("month 13", tb(2021, 13, 1, 0, 0, 0))
tt("month 0", tb(2021, 0, 1, 0, 0, 0))
tt("month -1", tb(2021, -1, 1, 0, 0, 0))
tt("month 25", tb(2021, 25, 1, 0, 0, 0))
tt("day 32 of January", tb(2021, 1, 32, 0, 0, 0))
tt("day 0", tb(2021, 3, 0, 0, 0, 0))
tt("day -1", tb(2021, 3, -1, 0, 0, 0))
tt("day 366 of 2021", tb(2021, 1, 366, 0, 0, 0))
tt("day 400", tb(2021, 1, 400, 0, 0, 0))
tt("Feb 30 2021", tb(2021, 2, 30, 0, 0, 0))
tt("Feb 29 2020", tb(2020, 2, 29, 0, 0, 0))
tt("Feb 29 2021", tb(2021, 2, 29, 0, 0, 0))
tt("Feb 29 1900", tb(1900, 2, 29, 0, 0, 0))
tt("hour 24", tb(2021, 1, 1, 24, 0, 0))
tt("hour 25", tb(2021, 1, 1, 25, 0, 0))
tt("hour -1", tb(2021, 1, 1, -1, 0, 0))
tt("min 60", tb(2021, 1, 1, 0, 60, 0))
tt("min 1440", tb(2021, 1, 1, 0, 1440, 0))
tt("sec 60", tb(2021, 1, 1, 0, 0, 60))
tt("sec -1", tb(2021, 1, 1, 0, 0, -1))
tt("sec 86400", tb(2021, 1, 1, 0, 0, 86400))
tt("sec 1e9", tb(2021, 1, 1, 0, 0, 1e9))
tt("float year", { year = 2020.9, month = 1, day = 1, hour = 0 })
tt("float month", { year = 2020, month = 1.9, day = 1, hour = 0 })
tt("float day", { year = 2020, month = 1, day = 1.5, hour = 0 })
tt("float hour", { year = 2020, month = 1, day = 1, hour = 0.5 })
tt("float sec", { year = 2020, month = 1, day = 1, hour = 0, sec = 1.9 })
tt("string fields", { year = "2020", month = "1", day = "1", hour = "0" })
tt("bad string field", { year = "abc", month = 1, day = 1 })
tt("missing year", { month = 1, day = 1, hour = 0 })
tt("missing month", { year = 2020, day = 1, hour = 0 })
tt("missing day", { year = 2020, month = 1, hour = 0 })
tt("empty table", {})
tt("year 2038-01-19 03:14:08", tb(2038, 1, 19, 3, 14, 8))
tt("year 2100", tb(2100, 1, 1, 0, 0, 0))
tt("year 3000", tb(3000, 1, 1, 0, 0, 0))
tt("year 10000", tb(10000, 1, 1, 0, 0, 0))
tt("year 100000", tb(100000, 1, 1, 0, 0, 0))
tt("year -1", tb(-1, 1, 1, 0, 0, 0))
tt("year 1e9", tb(1e9, 1, 1, 0, 0, 0))
tt("year 2^31", tb(2 ^ 31, 1, 1, 0, 0, 0))
tt("year 1e15", tb(1e15, 1, 1, 0, 0, 0))
tt("nan field", tb(2020, 0 / 0, 1, 0, 0, 0))
tt("inf field", tb(2020, 1, 1 / 0, 0, 0, 0))
tt("table arg nil", nil)
-- does os.time(t) change t?
do
    local t = tb(2021, 13, 32, 25, 61, 61)
    local r = os.time(t)
    out("NORMALISE t after os.time: " .. tostring(t.year) .. "-" .. tostring(t.month) .. "-" .. tostring(t.day) .. " " .. tostring(t.hour) .. ":" .. tostring(t.min) .. ":" .. tostring(t.sec) .. " wday=" .. tostring(t.wday) .. " yday=" .. tostring(t.yday) .. " isdst=" .. tostring(t.isdst) .. " r=" .. tostring(r))
end
-- os.time() now, os.clock, difftime, getenv
do
    local a = os.time()
    out("NOW type=" .. type(a) .. " value=" .. tostring(a))
    out("NOW2 value=" .. tostring(os.time()))
    for _, n in ipairs({ "clock", "difftime", "getenv", "exit", "remove", "rename", "tmpname", "setlocale", "execute" }) do
        out("OS " .. n .. " " .. type(os[n]))
    end
    if os.difftime then out("difftime(5,3)=" .. tostring(os.difftime(5, 3))) end
    if os.clock then out("clock=" .. tostring(os.clock()) .. " later=" .. tostring(os.clock())) end
    out("getTimestamp " .. tostring(getTimestamp and getTimestamp()) .. " getTimestampMs " .. tostring(getTimestampMs and getTimestampMs()))
    out("System.currentTimeMillis " .. tostring(System and System.currentTimeMillis and System.currentTimeMillis()))
end
-- os.date
local function dd(fmt, t)
    local ok, r
    if t == nil then ok, r = pcall(os.date, fmt) else ok, r = pcall(os.date, fmt, t) end
    if ok and type(r) == "table" then
        local keys = {}
        for k in pairs(r) do keys[#keys + 1] = k end
        table.sort(keys)
        local parts = {}
        for _, k in ipairs(keys) do parts[#parts + 1] = k .. "=" .. tostring(r[k]) end
        r = "{" .. table.concat(parts, ",") .. "}"
    end
    out("DATE " .. tostring(fmt) .. " @" .. tostring(t) .. " => " .. (ok and tostring(r) or ("ERR " .. tostring(r))))
end
local times = { 0, 1, 86399, 86400, 951782400, 1000000000, 1234567890, 1577836800, 1615705200, 1636265400, 1700000000, 2147483647, 2147483648, 4102444800, -1, -86400, -2208988800, 253402300799, 253402300800, 1.5, 1e12, 1e14, 2 ^ 53, 1e300 }
for _, t in ipairs(times) do dd("%Y-%m-%d %H:%M:%S", t) end
for _, t in ipairs(times) do dd("!%Y-%m-%d %H:%M:%S", t) end
for _, t in ipairs({ 0, 951782400, 1615705200, 1636265400, 1700000000 }) do
    dd("*t", t); dd("!*t", t)
end
for _, f in ipairs({ "%a", "%A", "%b", "%B", "%c", "%d", "%H", "%I", "%j", "%m", "%M", "%p", "%S", "%U", "%w", "%W", "%x", "%X", "%y", "%Y", "%Z", "%z", "%%", "%e", "%D", "%F", "%T", "%R", "%s", "%u", "%V", "%G", "%g", "%h", "%n", "%t", "%k", "%l", "%C", "%E", "%Ec", "%Od", "%Q", "%", "abc", "" }) do
    dd(f, 1700000000)
    dd("!" .. f, 1700000000)
end
dd("%c", 0); dd("%x", 0); dd("%X", 0); dd("%p", 0); dd("%p", 43200); dd("%I", 0); dd("%I", 43200); dd("%U", 1700000000); dd("%j", 1700000000)
dd("%Y-%m-%d", nil)
dd("*t", nil)
dd(nil, 0)
dd(5, 0)
dd("%Y", "abc")
dd("%Y", "1700000000")
dd("%Y", {})
dd("%Y", -1e18)
dd("%Y", 1e18)
do
    local t = os.date("*t", 1700000000)
    out("ROUNDTRIP os.time(os.date('*t', 1700000000)) = " .. tostring(os.time(t)))
    local u = os.date("!*t", 1700000000)
    out("ROUNDTRIP os.time(os.date('!*t', 1700000000)) = " .. tostring(os.time(u)))
    local w = os.date("*t", 1636265400)
    out("ROUNDTRIP2 os.time(os.date('*t', 1636265400)) = " .. tostring(os.time(w)) .. " isdst=" .. tostring(w.isdst))
end
