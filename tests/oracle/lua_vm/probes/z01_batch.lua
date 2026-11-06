-- combined batch of d03_depth_bounded, d02_depth2 and n01_format (one server run)
-- ===== d03_depth_bounded =====
do
-- call depth limits with a small, fixed number of overflow events (each overflow writes a stack trace to the server log):
-- every mode is tried at its expected limit and one more, plus three repeats at the edge for the modes that were unstable.
local function plain(n) if n == 0 then return 0 end return 1 + plain(n - 1) end
local modes = {}
local function add(name, edge, make) modes[#modes + 1] = { name, edge, make } end
add("plain recursion", 992, function() return plain end)
add("through pcall", 496, function() local f; f = function(n) if n == 0 then return 0 end local ok, r = pcall(f, n - 1) if not ok then error(r, 0) end return r + 1 end return f end)
add("through __index function", 590, function() local t; t = setmetatable({}, { __index = function(_, k) if k == 0 then return 0 end return t[k - 1] + 1 end }) return function(n) return t[n] end end)
add("through __call", 992, function() local o; o = setmetatable({}, { __call = function(_, n) if n == 0 then return 0 end return o(n - 1) + 1 end }) return function(n) return o(n) end end)
add("through __add", 590, function() local mt = {}; local function mk(n) return setmetatable({ n = n }, mt) end mt.__add = function(a, b) if a.n == 0 then return 0 end return (mk(a.n - 1) + b) + 1 end return function(n) return mk(n) + mk(0) end end)
add("through __tostring", 495, function() local mt = {}; local function mk(n) return setmetatable({ n = n }, mt) end mt.__tostring = function(s) if s.n == 0 then return "0" end return tostring(mk(s.n - 1)) .. "x" end return function(n) return #tostring(mk(n)) end end)
add("through string.gsub callback", 330, function() local f; f = function(n) if n == 0 then return 0 end local r = 0 string.gsub("a", "a", function() r = f(n - 1) + 1 end) return r end return f end)
add("through table.sort comparator", 118, function() local f; f = function(n) if n == 0 then return 0 end local r = 0 table.sort({ 2, 1 }, function(a, b) r = f(n - 1) + 1 return a < b end) return r end return f end)
add("through loadstring call", 992, function() local f; f = function(n) if n == 0 then return 0 end return loadstring("local f, n = ... return f(n - 1) + 1")(f, n) end return f end)
local function short(e) return (tostring(e):gsub("java%.lang%.RuntimeException: ", ""):gsub("\n.*", "")):sub(1, 80) end
for _, m in ipairs(modes) do
    local name, edge, run = m[1], m[2], m[3]()
    local lo = pcall(run, edge - 1)
    local at = pcall(run, edge)
    local ok2, e2 = pcall(run, edge + 1)
    local again = {}
    for i = 1, 3 do again[i] = tostring((pcall(run, edge))) end
    out("D3 " .. name .. " expected_edge=" .. edge .. " (edge-1) ok=" .. tostring(lo) .. " (edge) ok=" .. tostring(at) .. " (edge+1) ok=" .. tostring(ok2) .. " err=[" .. short(e2) .. "] repeats(edge)=" .. table.concat(again, ","))
end

end
-- ===== d02_depth2 =====
do
-- call depth: does the limit move one for one with the depth already used, is it stable between repeats, coroutines, error text
local function plain(n) if n == 0 then return 0 end return 1 + plain(n - 1) end
local function ok(run, n) return (pcall(run, n)) end
local function bisect(run, lo, hi)
    while hi - lo > 1 do
        local mid = math.floor((lo + hi) / 2)
        if ok(run, mid) then lo = mid else hi = mid end
    end
    return lo
end
-- 1. base shift: run the recursion from inside k plain calls
local function shifted(k)
    local function down(i, body) if i == 0 then return body() end local r = down(i - 1, body) return r end
    return bisect(function(n) return down(k, function() return plain(n) end) end, 800, 1100)
end
for _, k in ipairs({ 0, 1, 5, 100 }) do out("D2 base shift k=" .. k .. " max_ok=" .. shifted(k)) end
-- 2. repeats in the same process
local reps = {}
for i = 1, 3 do reps[i] = bisect(plain, 900, 1100) end
out("D2 repeats plain " .. table.concat(reps, ","))
-- 3. warm up (JIT) then measure again
for i = 1, 3000 do plain(50) end
out("D2 after warmup plain " .. bisect(plain, 900, 1100))
-- 6. through loadstring chunks and unpack
do
    local run = function(n) local f f = function(k) if k == 0 then return 0 end return 1 + f(k - 1) end return f(n) end
    out("D2 closure recursion " .. bisect(run, 900, 1100))
end
-- 7. string.rep + recursion text of the error and what a script sees after
do
    local ok1, e1 = pcall(plain, 1100)
    out("D2 error value type=" .. type(e1) .. " text=[" .. tostring(e1):gsub("\n", "\\n") .. "] after: " .. tostring(pcall(plain, 10)))
    out("D2 infinite recursion ok=" .. tostring(ok2) .. " text=[" .. tostring(e2) .. "] second=[" .. tostring(e3):gsub("\n", "\\n") .. "]")
end
-- 8. infinite tail call is not tested (would not end)
-- 9. recursion through a for-in iterator and through __index with 2 levels per call
do
    local t = setmetatable({}, { __index = function(_, k) if k == 0 then return 0 end return 0 + 1 end })
    out("D2 __index simple ok " .. tostring(t[5]))
end
-- 10. stack of values: many arguments and many locals in recursion
do
    local function wide(n, a, b, c, d, e, f, g, h) if n == 0 then return 0 end return 1 + wide(n - 1, a, b, c, d, e, f, g, h) end
    out("D2 wide frames " .. bisect(wide, 700, 1100))
    local function manyret(n) if n == 0 then return 1, 2, 3, 4, 5, 6, 7, 8 end return manyret(n - 1) end
    out("D2 many returns (tail) " .. tostring(pcall(manyret, 5000)))
    local function manyloc(n) local a1, a2, a3, a4, a5, a6, a7, a8, a9, a10 = 1, 2, 3, 4, 5, 6, 7, 8, 9, 10 if n == 0 then return 0 end return 1 + manyloc(n - 1) end
    out("D2 many locals " .. bisect(manyloc, 700, 1100))
end

end
-- ===== n01_format =====
do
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

end
