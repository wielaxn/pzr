-- %e %E %g %G %f with various precisions, widths and flags (values kept in the safe range: no 1e-300 or 1e300, which hang or fail)
local vals = { 0, 1, -1, 0.5, 0.1, 1 / 3, 2 / 3, 123.456, 1234567.891, 1e-5, 0.000123456, 12345678, 1e15, 3.14159265358979, 2.5, 0.05, 99.99, 0.99999, 1e21, 5e-7, 100, 1e5, 123456789.123 }
local fmts = { "%e", "%.0e", "%.3e", "%.10e", "%E", "%.2E", "%g", "%.3g", "%.10g", "%G", "%.2G", "%f", "%.0f", "%.3f", "%10.3f", "%-10.3f|", "%+.2f", "% .2f", "%010.3f", "%#.0f", "%#g", "%#x", "%5.1f", "%.1f", "%.20f" }
for _, f in ipairs(fmts) do
    local parts = {}
    for _, v in ipairs(vals) do
        local ok, s = pcall(string.format, f, v)
        parts[#parts + 1] = ok and s or ("ERR:" .. tostring(s):sub(1, 40))
    end
    out("FMT " .. f .. " => " .. table.concat(parts, " ; "))
end
for _, f in ipairs({ "%d", "%5d", "%-5d|", "%05d", "%+d", "% d", "%i", "%u", "%x", "%X", "%o", "%.3d", "%c", "%5.2s", "%q" }) do
    local parts = {}
    for _, v in ipairs({ 0, 1, -1, 42, 255, 1234567, 2 ^ 31, -2 ^ 31, 2 ^ 32 + 5, 65, 3.7, -3.7 }) do
        local ok, s = pcall(string.format, f, v)
        parts[#parts + 1] = ok and s or ("ERR:" .. tostring(s):sub(1, 40))
    end
    out("FMTI " .. f .. " => " .. table.concat(parts, " ; "))
end
T("time 1582-10-04", function() return os.time({ year = 1582, month = 10, day = 4, hour = 0 }) end)
T("time 1582-10-05", function() return os.time({ year = 1582, month = 10, day = 5, hour = 0 }) end)
T("time 1582-10-15", function() return os.time({ year = 1582, month = 10, day = 15, hour = 0 }) end)
T("time 1500-03-01", function() return os.time({ year = 1500, month = 3, day = 1, hour = 0 }) end)
T("time 0001-01-01", function() return os.time({ year = 1, month = 1, day = 1, hour = 0 }) end)
T("date 1582-10-04", function() return os.date("%Y-%m-%d %A", -12219379200) end)
T("date 1582-10-15", function() return os.date("%Y-%m-%d %A", -12219292800) end)
T("date -62135769600 (year 1)", function() return os.date("%Y-%m-%d", -62135769600) end)
T("date -62167219200 (year 0)", function() return os.date("%Y-%m-%d", -62167219200) end)
T("date -1e11", function() return os.date("%Y-%m-%d", -1e11) end)
T("date 0 *t wday yday", function() local t = os.date("*t", 0) return t.wday, t.yday, t.month, t.day end)
T("date 86400*3 *t wday", function() local t = os.date("*t", 86400 * 3) return t.wday, t.yday end)
T("date isdst key", function() local t = os.date("*t", 0) return tostring(t.isdst), tostring(t.milli) end)
T("difftime(5)", function() return os.difftime(5) end)
T("difftime(3,5)", function() return os.difftime(3, 5) end)
T("os.time float table value", function() return os.time({ year = 2020, month = 1, day = 1, hour = 0, min = 0, sec = 0.9 }) end)
T("os.time year 9999 12 31", function() return os.time({ year = 9999, month = 12, day = 31, hour = 23, min = 59, sec = 59 }) end)
T("os.time returns fractional?", function() local a = os.time(); return a ~= math.floor(a), a - math.floor(a) < 1 end)
T("os.date with negative fractional", function() return os.date("%Y-%m-%d %H:%M:%S", -0.5) end)
T("os.date 2.9", function() return os.date("%H:%M:%S", 2.9) end)
T("os.date '%Y' of 1e10", function() return os.date("%Y", 1e10) end)
