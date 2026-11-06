-- call depth part 3: frames with many registers, loadstring recursion, and a second bisection of the modes that go through Java (fixed small ranges)
local function ok(run, n) return (pcall(run, n)) end
local function bisect(run, lo, hi)
    while hi - lo > 1 do
        local mid = math.floor((lo + hi) / 2)
        if ok(run, mid) then lo = mid else hi = mid end
    end
    return lo
end
-- 1. registers per frame
for _, k in ipairs({ 0, 6, 14, 30, 60 }) do
    local names, vals = {}, {}
    for i = 1, k do names[i] = "a" .. i; vals[i] = tostring(i) end
    local src = "local function f(n) " .. (k > 0 and ("local " .. table.concat(names, ",") .. " = " .. table.concat(vals, ",") .. " ") or "")
        .. "if n == 0 then return 0 end local r = f(n - 1) return r + 1 end return f"
    local f = loadstring(src)()
    out("Z2 frame with " .. k .. " extra locals max_ok=" .. bisect(f, 1, 1100))
end
-- 2. loadstring recursion
do
    local f; f = function(n) if n == 0 then return 0 end local r = loadstring("local f, n = ... local r = f(n - 1) return r + 1")(f, n) return r end
    out("Z2 through loadstring call max_ok=" .. bisect(f, 100, 992))
end
-- 3. Java-stack modes, second measurement (fresh closures)
local function idx() local t; t = setmetatable({}, { __index = function(_, k) if k == 0 then return 0 end return t[k - 1] + 1 end }) return function(n) return t[n] end end
local function tos() local mt = {}; local function mk(n) return setmetatable({ n = n }, mt) end mt.__tostring = function(s) if s.n == 0 then return "0" end return tostring(mk(s.n - 1)) .. "x" end return function(n) return #tostring(mk(n)) end end
local function gs() local f; f = function(n) if n == 0 then return 0 end local r = 0 string.gsub("a", "a", function() r = f(n - 1) + 1 end) return r end return f end
local function srt() local f; f = function(n) if n == 0 then return 0 end local r = 0 table.sort({ 2, 1 }, function(a, b) r = f(n - 1) + 1 return a < b end) return r end return f end
local function add() local mt = {}; local function mk(n) return setmetatable({ n = n }, mt) end mt.__add = function(a, b) if a.n == 0 then return 0 end return (mk(a.n - 1) + b) + 1 end return function(n) return mk(n) + mk(0) end end
for _, m in ipairs({ { "__index", idx, 400, 700 }, { "__tostring", tos, 400, 600 }, { "gsub callback", gs, 250, 400 }, { "sort comparator", srt, 80, 160 }, { "__add", add, 400, 700 } }) do
    local a = bisect(m[2](), m[3], m[4])
    local b = bisect(m[2](), m[3], m[4])
    out("Z2 " .. m[1] .. " bisect twice (fresh closures): " .. a .. ", " .. b)
end
