-- (superseded by d03_depth_bounded: this exponential search logged one stack trace per overflow and filled the disk when a mode
-- cascaded; do not run it). Kept for the mode list only.
-- call depth limits: for each way of nesting calls, the largest depth that works and the smallest that fails (bisected), the error text
local modes = {}
local function add(name, make) modes[#modes + 1] = { name, make } end
-- each make() returns a function run(n) that nests n levels and returns n when it completes
add("plain recursion (non-tail, 1+f)", function()
    local function f(n) if n == 0 then return 0 end return 1 + f(n - 1) end
    return f end)
add("plain recursion (non-tail, f then add via local)", function()
    local function f(n) if n == 0 then return 0 end local r = f(n - 1) return r + 1 end
    return f end)
add("tail calls", function()
    local function f(n, acc) if n == 0 then return acc end return f(n - 1, acc + 1) end
    return function(n) return f(n, 0) end end)
add("through pcall (f calls pcall(f))", function()
    local f
    f = function(n) if n == 0 then return 0 end local ok, r = pcall(f, n - 1) if not ok then error(r, 0) end return r + 1 end
    return f end)
add("through __index function", function()
    local t
    t = setmetatable({}, { __index = function(_, k) if k == 0 then return 0 end return t[k - 1] + 1 end })
    return function(n) return t[n] end end)
add("through __call", function()
    local obj
    obj = setmetatable({}, { __call = function(_, n) if n == 0 then return 0 end return obj(n - 1) + 1 end })
    return function(n) return obj(n) end end)
add("through __add", function()
    local mt = {}
    local function mk(n) return setmetatable({ n = n }, mt) end
    mt.__add = function(a, b) if a.n == 0 then return 0 end return (mk(a.n - 1) + b) + 1 end
    return function(n) return mk(n) + mk(0) end end)
add("through __tostring", function()
    local mt = {}
    local function mk(n) return setmetatable({ n = n }, mt) end
    mt.__tostring = function(s) if s.n == 0 then return "0" end return tostring(mk(s.n - 1)) .. "x" end
    return function(n) return #tostring(mk(n)) end end)
add("through string.gsub callback", function()
    local f
    f = function(n) if n == 0 then return 0 end local r = 0 string.gsub("a", "a", function() r = f(n - 1) + 1 end) return r end
    return f end)
add("through table.sort comparator", function()
    local f
    f = function(n) if n == 0 then return 0 end local r = 0 table.sort({ 2, 1 }, function(a, b) r = f(n - 1) + 1 return a < b end) return r end
    return f end)
add("through coroutine resume", function()
    local f
    f = function(n) if n == 0 then return 0 end local c = coroutine.create(f) local ok, r = coroutine.resume(c, n - 1) if not ok then error(r, 0) end return r + 1 end
    return f end)
add("through loadstring call", function()
    local f
    f = function(n) if n == 0 then return 0 end return loadstring("local f, n = ... return f(n - 1) + 1")(f, n) end
    return f end)
add("through select/unpack varargs", function()
    local f
    f = function(n, ...) if n == 0 then return select("#", ...) end return f(n - 1, n, ...) end
    return function(n) return f(n) end end)
local function try(run, n)
    local ok, r = pcall(run, n)
    return ok, r
end
local function errtxt(r) return (tostring(r):gsub("[\r\n]+", " ")) end
for _, m in ipairs(modes) do
    local name, run = m[1], m[2]()
    local ok1 = try(run, 10)
    if not ok1 then out("D " .. name .. " => fails already at depth 10") else
        -- exponential search
        local lo, hi = 10, nil
        local n = 20
        local limit = 2000000
        while n <= limit do
            local ok = try(run, n)
            if ok then lo = n; n = n * 2 else hi = n; break end
        end
        if not hi then out("D " .. name .. " => no failure up to " .. lo)
        else
            while hi - lo > 1 do
                local mid = math.floor((lo + hi) / 2)
                if try(run, mid) then lo = mid else hi = mid end
            end
            local okH, rH = try(run, hi)
            -- stability: re-test neighbours and a few smaller depths
            local again = { try(run, lo), not try(run, hi), try(run, lo - 1), try(run, lo - 7) }
            out("D " .. name .. " => max_ok=" .. lo .. " min_fail=" .. hi .. " error=[" .. errtxt(rH) .. "] recheck=" .. tostring(again[1]) .. "," .. tostring(again[2]) .. "," .. tostring(again[3]))
        end
    end
end
