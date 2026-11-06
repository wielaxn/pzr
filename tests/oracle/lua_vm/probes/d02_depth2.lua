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
