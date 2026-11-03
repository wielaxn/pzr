-- pzr Lua VM probes: a battery of small synthetic snippets, written for this project.
-- Defines the global PzrLuaVm only; nothing runs at load time. Two hosts run the same file so results can be
-- diffed: the oracle mod (scenario "luavm", inside the stock server) and spikes/lua-load (stock Lua 5.1 and
-- LuaJIT through mlua). Keep this file valid for all three: plain 5.1 syntax, no unusual escapes in literals.
-- Every probe yields one string. Values render as "type:text"; tables, functions and other reference values
-- render as the bare type name, because their addresses vary between runs.

PzrLuaVm = {}

local compile = loadstring or load
local probes = {}

local function render(t, from, to)
    if to < from then return "(none)" end
    local parts = {}
    for i = from, to do
        local v = t[i]
        local ty = type(v)
        if ty == "string" or ty == "number" or ty == "boolean" or ty == "nil" then
            parts[#parts + 1] = ty .. ":" .. tostring(v)
        else
            parts[#parts + 1] = ty
        end
    end
    return table.concat(parts, " | ")
end

local function packed(...)
    return select("#", ...), { ... }
end

local function errText(e)
    if type(e) ~= "string" then return type(e) .. ":" .. tostring(e) end
    local s = string.gsub(e, "^[^:]*:%d+: ", "")
    return s
end

local function P(name, fn) probes[#probes + 1] = { name, fn } end
-- E: compile a source string, run it, return what it returns ("compile-error" if it does not compile).
local function E(name, src)
    P(name, function()
        if not compile then return "no-compile-function" end
        local f = compile(src)
        if not f then return "compile-error" end
        return f()
    end)
end
-- C: only whether a source string compiles.
local function C(name, src)
    P(name, function()
        if not compile then return "no-compile-function" end
        if compile(src) then return "ok" end
        return "compile-error"
    end)
end

local function sortedKeys(t)
    local ks = {}
    for k in pairs(t) do ks[#ks + 1] = tostring(k) end
    table.sort(ks)
    return ks
end

local function setOf(list)
    local s = {}
    for _, n in ipairs(list) do s[n] = true end
    return s
end

local function extras(tbl, std)
    if type(tbl) ~= "table" then return "not-a-table" end
    local ok = setOf(std)
    local out = {}
    for _, k in ipairs(sortedKeys(tbl)) do
        if not ok[k] then out[#out + 1] = k end
    end
    return "[" .. table.concat(out, ",") .. "]"
end

local function missing(tbl, std)
    if type(tbl) ~= "table" then return "not-a-table" end
    local out = {}
    for _, n in ipairs(std) do
        if tbl[n] == nil then out[#out + 1] = n end
    end
    return "[" .. table.concat(out, ",") .. "]"
end

local function keysOf(t)
    local ks = {}
    for k in pairs(t) do ks[#ks + 1] = tostring(k) end
    return table.concat(ks, ",")
end

----------------------------------------------------------------------------------------------------------
-- 1. number to string
----------------------------------------------------------------------------------------------------------
local numbers = {
    { "0.1", 0.1 }, { "1/3", 1 / 3 }, { "2/3", 2 / 3 }, { "10/3", 10 / 3 }, { "0.1+0.2", 0.1 + 0.2 },
    { "1", 1 }, { "3.0", 3.0 }, { "-3.0", -3.0 }, { "100", 100 }, { "1e3", 1e3 }, { "1e14", 1e14 },
    { "1e15", 1e15 }, { "1e16", 1e16 }, { "1e17", 1e17 }, { "1e100", 1e100 }, { "1e-5", 1e-5 },
    { "1e-4", 1e-4 }, { "123456789012", 123456789012 }, { "123456789012345", 123456789012345 },
    { "2^31", 2 ^ 31 }, { "2^32", 2 ^ 32 }, { "2^53", 2 ^ 53 }, { "2^53+1", 2 ^ 53 + 1 }, { "2^63", 2 ^ 63 },
    { "2^64", 2 ^ 64 }, { "2^0.5", 2 ^ 0.5 }, { "3.14159265358979", 3.14159265358979 },
    { "1e15+0.5", 1e15 + 0.5 }, { "0.5", 0.5 }, 
    { "255/5", 255 / 5 }, { "7%3", 7 % 3 }, { "-7%3", -7 % 3 }, { "7%-3", 7 % -3 }, { "5.5%2", 5.5 % 2 },
    { "-0", -0 }, { "0*-1", 0 * -1 }, { "math.huge", math.huge }, { "-math.huge", -math.huge }, { "math.pi", math.pi },
    { "2147483647+1", 2147483647 + 1 }, { "math.sqrt(-1)", math.sqrt(-1) },
    { "math.floor(-0.5)", math.floor(-0.5) }, { "math.ceil(-0.5)", math.ceil(-0.5) },
    { "math.floor(2^53)", math.floor(2 ^ 53) }, { "math.floor(3.7)", math.floor(3.7) },
    { "math.fmod(-7,3)", math.fmod(-7, 3) }, { "math.abs(-0)", math.abs(-0) },
}
for _, e in ipairs(numbers) do
    P("tostring(" .. e[1] .. ")", function() return tostring(e[2]) end)
end
for k = 9, 16 do
    P("tostring(10^" .. k .. ")", function() return tostring(10 ^ k) end)
    P("tostring(10^" .. k .. "+7)", function() return tostring(10 ^ k + 7) end)
end
for _, e in ipairs({ { "0.001", 0.001 }, { "0.00099", 0.00099 }, { "123456.789", 123456.789 },
    { "1234567.5", 1234567.5 }, { "12345678.5", 12345678.5 }, { "9999999.5", 9999999.5 }, { "0.1+0.7", 0.1 + 0.7 },
    { "100/3", 100 / 3 }, { "-1.5e-7", -1.5e-7 } }) do
    P("tostring(fraction " .. e[1] .. ")", function() return tostring(e[2]) end)
end
-- Large literals go through the compiler at run time: a file that fails to compile would lose every probe.
for _, lit in ipairs({ "9223372036854775807", "12345678901234567890", "0xFFFFFFFF", "0xFFFFFFFFFFFFFFFF", "5e-324",
    "1.5e300", "0x7FFFFFFF", "4294967296", "1e309" }) do
    E("tostring(literal " .. lit .. ")", "return tostring(" .. lit .. ")")
end
local ZERO = 0 -- an upvalue, so 1 / ZERO is never folded by the compiler
-- Division by zero is computed at run time (a constant 1/0 is folded by the compiler, and the folding differs).
P("tostring(1/0)", function() local z = 0 return tostring(1 / z) end)
P("tostring(-1/0)", function() local z = 0 return tostring(-1 / z) end)
P("tostring(0/0)", function() local z = 0 return tostring(z / z) end)
P("tostring(-(0/0))", function() local z = 0 return tostring(-(z / z)) end)
P("tostring(constant 1/0)", function() return tostring(1 / 0) end)
P("tostring(constant -1/0)", function() return tostring(-1 / 0) end)
P("tostring(constant 0/0)", function() return tostring(0 / 0) end)
P("concat 1 .. ''", function() return 1 .. "" end)
P("concat 1.5 .. ''", function() return 1.5 .. "" end)
P("concat 2^53 .. ''", function() return 2 ^ 53 .. "" end)
P("concat 10 .. 20", function() return 10 .. 20 end)
P("concat 3.0 .. ''", function() return 3.0 .. "" end)
P("number type of 3.0 and 3", function() return type(3.0), type(3), 3 == 3.0 end)
P("0/0 ~= 0/0", function() local n = ZERO / ZERO return n ~= n, n == n end)
P("math.huge == 1/0", function() return math.huge == 1 / 0 end)
P("1/-0 sign", function() local z = 0 return 1 / -z, 1 / (-z) end)
P("2^53+1 == 2^53", function() return 2 ^ 53 + 1 == 2 ^ 53 end)
P("2147483647+1 == 2^31", function() return 2147483647 + 1 == 2 ^ 31 end)
P("2^1024", function() return tostring(2 ^ 1024) end)
P("1e308*10", function() return tostring(1e308 * 10) end)
P("5 % 0", function() return tostring(5 % 0) end)
P("-5 % 0", function() return tostring(-5 % 0) end)
P("math.floor(1e18)", function() return tostring(math.floor(1e18)) end)
P("3 % 2.5", function() return tostring(3 % 2.5) end)
P("integer for loop sum", function() local s = 0 for i = 1, 100 do s = s + i end return s end)
P("float for loop step 0.5", function() local o = {} for i = 1, 2, 0.5 do o[#o + 1] = tostring(i) end return table.concat(o, ",") end)
P("for loop 10,1,-3", function() local o = {} for i = 10, 1, -3 do o[#o + 1] = tostring(i) end return table.concat(o, ",") end)
P("for loop 1,0 (no iteration)", function() local n = 0 for _ = 1, 0 do n = n + 1 end return n end)
P("for loop 0.1 step accumulation", function() local n = 0 for _ = 0, 1, 0.1 do n = n + 1 end return n end)
E("for with string limits", "local n = 0 for i = '1', 2 do n = n + 1 end return n")
E("for with step 0", "local n = 0 for i = 1, 3, 0 do n = n + 1 if n > 5 then break end end return n")

----------------------------------------------------------------------------------------------------------
-- 2. string to number and coercion
----------------------------------------------------------------------------------------------------------
local toNumber = { "10", "10.0", "0x10", "0x1F", "1e2", " 5 ", "5x", "", "inf", "nan", "0b1", "1_0", ".5", "5.",
    "-5", "+5", "- 5", "0x", "1e", "1e+2", "0X1p4", "08", "1,5", "  ", "1 2", "9007199254740993", "-0" }
for _, s in ipairs(toNumber) do
    P("tonumber('" .. s .. "')", function() return tonumber(s) end)
end
P("tonumber('10',2)", function() return tonumber("10", 2) end)
P("tonumber('ff',16)", function() return tonumber("ff", 16) end)
P("tonumber('zz',36)", function() return tonumber("zz", 36) end)
P("tonumber(nil)", function() return tonumber(nil) end)
P("tonumber(true)", function() return tonumber(true) end)
P("tonumber({})", function() return tonumber({}) end)
P("'10'+5", function() return "10" + 5 end)
P("'0x10'+0", function() return "0x10" + 0 end)
P("'abc'+1", function() return "abc" + 1 end)
P("'5'*'2'", function() return "5" * "2" end)
P("'1e1'+0", function() return "1e1" + 0 end)
P("1 < '2'", function() return 1 < "2" end)
P("'10' == 10", function() return "10" == 10 end)
P("'a' < 'b', 'a' < 'B'", function() return "a" < "b", "a" < "B", "Z" < "a", "" < "a" end)
P("nil + 1", function() local x return x + 1 end)
P("{} .. ''", function() return {} .. "" end)
P("nil .. ''", function() local x return x .. "" end)
P("#nil", function() local x return #x end)
P("-'2'", function() return -"2" end)
P("2^'3'", function() return 2 ^ "3" end)
P("'3' % 2", function() return "3" % 2 end)

----------------------------------------------------------------------------------------------------------
-- 3. string.format and tostring
----------------------------------------------------------------------------------------------------------
local fmt = {
    { "%d", 3 }, { "%d", 3.0 }, { "%d", 3.5 }, { "%d", -3.5 }, { "%d", -3 }, { "%d", 2 ^ 31 }, { "%d", 2 ^ 53 },
    { "%d", 2 ^ 62 }, { "%d", 1e100 }, { "%d", "10" }, { "%d", "abc" }, { "%d", ZERO / ZERO }, { "%d", 1 / ZERO },
    { "%i", 7 }, { "%u", 7 }, { "%5d", 42 }, { "%-5d|", 42 }, { "%05d", 42 }, { "%+d", 42 }, { "% d", 42 },
    { "%x", 255 }, { "%X", 255 }, { "%x", -1 }, { "%o", 8 }, { "%c", 65 }, { "%5.2f", 2 / 3 },
    { "%.2f", 0.005 }, { "%.2f", 1.005 }, { "%.0f", 0.5 }, { "%.0f", 1.5 }, { "%.0f", 2.5 }, { "%f", 1 },
    { "%f", 1 / 3 }, { "%.3f", 2 ^ 53 }, { "%.0f", 2 ^ 63 }, { "%f", 1 / ZERO }, { "%f", -1 / ZERO }, { "%f", ZERO / ZERO },
    { "%.14g", 0.1 }, { "%g", 0.1 }, { "%g", 100000 }, { "%g", 1000000 }, { "%g", 1e-5 }, { "%g", 1e20 },
    { "%.3g", 1234.5678 }, { "%e", 12345.678 }, { "%.2e", 0.000123 }, { "%s", 1 }, { "%s", 1.0 }, { "%s", 1.5 },
    { "%s", 0.1 }, { "%s", 1e15 }, { "%s", 2 ^ 53 }, { "%s", nil }, { "%s", true }, { "%s", false },
    { "%5s|", "ab" }, { "%-5s|", "ab" }, { "%.1s", "abc" }, { "%q", "a\nb\"c\\d" }, { "%q", 1 }, { "%%", 1 },
    { "%5.1s|", "abc" }, { "%s %s", 1 }, { "%z", 1 }, { "%", 1 }, { "%10.4f|", math.pi }, { "%.20f", 0.1 },
    { "%s", "a\0b" }, { "%d%%", 50 }, { "%3d|%-3d|", 5, 5 }, { "%.3d", 5 }, { "%#x", 255 }, { "%#o", 8 },
}
for i, e in ipairs(fmt) do
    -- Named by position: two arguments such as 3 and 3.0 print alike in some VMs, and names must stay unique.
    P("format #" .. i .. " '" .. e[1] .. "'", function() return string.format(e[1], e[2], e[3]) end)
end
P("format %s of table with __tostring", function()
    return string.format("%s", setmetatable({}, { __tostring = function() return "t" end }))
end)
P("format %s of table without __tostring (prefix)", function()
    return (string.gsub(string.format("%s", {}), "[: ]0?x?%x+$", ""))
end)
P("format %s of function (prefix)", function() return (string.gsub(string.format("%s", print), ":.*$", "")) end)
P("format %d of table", function() return string.format("%d", {}) end)
P("format with no args", function() return string.format("%d") end)
P("format('%s') no arg", function() return string.format("%s") end)
P("tostring(nil)", function() return tostring(nil) end)
P("tostring(true)", function() return tostring(true) end)
P("tostring()", function() return tostring() end)
P("tostring({}) prefix", function() return (string.gsub(tostring({}), ":.*$", "")) end)
P("tostring(print) prefix", function() return (string.gsub(tostring(print), ":.*$", "")) end)
P("tostring(function) prefix", function() return (string.gsub(tostring(function() end), ":.*$", "")) end)
P("tostring(coroutine) prefix", function()
    if not coroutine or not coroutine.create then return "no-coroutine" end
    return (string.gsub(tostring(coroutine.create(function() end)), ":.*$", ""))
end)
P("tostring with __tostring", function() return tostring(setmetatable({}, { __tostring = function() return "obj" end })) end)
P("tostring with __tostring returning number", function()
    return tostring(setmetatable({}, { __tostring = function() return 5 end }))
end)
P("tostring with __tostring returning table", function()
    return tostring(setmetatable({}, { __tostring = function() return {} end }))
end)
P("tostring with __tostring erroring", function()
    return tostring(setmetatable({}, { __tostring = function() error("boom") end }))
end)
P("concat table with __tostring", function()
    return "x" .. setmetatable({}, { __tostring = function() return "obj" end })
end)
P("concat with __concat", function()
    return "x" .. setmetatable({}, { __concat = function(a, b) return "cat" end })
end)
P("table.concat numbers", function() return table.concat({ 1, 2.5, "x", 1e15 }, ",") end)
P("table.concat with boolean", function() return table.concat({ 1, true }, ",") end)
P("table.concat range", function() return table.concat({ "a", "b", "c", "d" }, "-", 2, 3) end)
P("table.concat empty range", function() return table.concat({ "a" }, "-", 2, 1) end)

----------------------------------------------------------------------------------------------------------
-- 4. tables: iteration order, length, holes
----------------------------------------------------------------------------------------------------------
P("pairs order 8 hash keys", function()
    return keysOf({ alpha = 1, beta = 2, gamma = 3, delta = 4, epsilon = 5, zeta = 6, eta = 7, theta = 8 })
end)
P("pairs order inserted a..j ascending", function()
    local t = {}
    for _, k in ipairs({ "a", "b", "c", "d", "e", "f", "g", "h", "i", "j" }) do t[k] = true end
    return keysOf(t)
end)
P("pairs order inserted j..a descending", function()
    local t = {}
    for _, k in ipairs({ "j", "i", "h", "g", "f", "e", "d", "c", "b", "a" }) do t[k] = true end
    return keysOf(t)
end)
P("pairs order 3 keys", function() return keysOf({ one = 1, two = 2, three = 3 }) end)
P("pairs order 30 word keys", function()
    local t = {}
    local words = { "apple", "banana", "cherry", "date", "elder", "fig", "grape", "honey", "iris", "jade", "kiwi",
        "lemon", "mango", "nut", "olive", "pear", "quince", "rose", "sage", "thyme", "ugli", "vine", "wheat",
        "xigua", "yam", "zest", "Alpha", "Beta", "Gamma", "Delta" }
    for _, w in ipairs(words) do t[w] = true end
    return keysOf(t)
end)
P("pairs order mixed keys", function()
    return keysOf({ 10, 20, 30, x = 1, y = 2, [100] = 5, [-1] = 6, [2.5] = 7 })
end)
P("pairs order numeric keys 5..1 assigned", function()
    local t = {}
    for i = 5, 1, -1 do t[i] = i end
    return keysOf(t)
end)
P("pairs order sparse numeric keys", function()
    local t = {}
    for _, i in ipairs({ 50, 3, 17, 1000, 8, 2, 99, 4 }) do t[i] = i end
    return keysOf(t)
end)
P("pairs order boolean keys", function() return keysOf({ [true] = 1, [false] = 2 }) end)
P("pairs order constructor vs assignment", function()
    local a = { x = 1, y = 2, z = 3 }
    local b = {}
    b.z = 3 b.y = 2 b.x = 1
    return keysOf(a) .. " / " .. keysOf(b)
end)
P("pairs after removing a key", function()
    local t = { a = 1, b = 2, c = 3, d = 4 }
    t.b = nil
    t.e = 5
    return keysOf(t)
end)
P("pairs clearing during traversal", function()
    local t = { a = 1, b = 2, c = 3, d = 4 }
    local n = 0
    for k in pairs(t) do t[k] = nil n = n + 1 end
    return n
end)
P("pairs order hash keys then array keys", function()
    local t = {}
    t.x = 1 t[1] = 1 t[2] = 2 t.y = 2
    return keysOf(t)
end)
P("pairs order int keys assigned 3,1,2", function()
    local t = {}
    t[3] = 1 t[1] = 1 t[2] = 1
    return keysOf(t)
end)
P("pairs order int keys assigned 100,50,75", function()
    local t = {}
    t[100] = 1 t[50] = 1 t[75] = 1
    return keysOf(t)
end)
P("pairs order delete then reinsert", function()
    local t = { a = 1, b = 2, c = 3 }
    t.a = nil
    t.a = 1
    return keysOf(t)
end)
P("pairs order overwrite keeps position", function()
    local t = { a = 1, b = 2, c = 3 }
    t.a = 9
    return keysOf(t)
end)
P("pairs order 100 pseudo-random keys equals insertion order", function()
    local t, order, seen = {}, {}, {}
    local seed = 7
    for _ = 1, 100 do
        seed = (seed * 37 + 11) % 1009
        local k = "k" .. seed
        if not seen[k] then
            seen[k] = true
            order[#order + 1] = k
        end
        t[k] = true
    end
    local i = 0
    for k in pairs(t) do
        i = i + 1
        if order[i] ~= k then return "differs at " .. i end
    end
    return "same as insertion order, " .. i .. " keys"
end)
P("pairs order 300 integer keys inserted descending", function()
    local t = {}
    for i = 300, 1, -1 do t[i] = true end
    local first = {}
    for k in pairs(t) do
        first[#first + 1] = k
        if #first == 5 then break end
    end
    return table.concat(first, ",")
end)
P("pairs order float keys", function() return keysOf({ [0.5] = 1, [1.5] = 2, [0.25] = 3 }) end)
P("next({})", function() return next({}) end)
P("next first key of {a=1}", function() return next({ a = 1 }) end)
P("pairs of array part order", function() return keysOf({ "a", "b", "c" }) end)
P("ipairs stops at nil", function()
    local n = 0
    for _ in ipairs({ 1, 2, nil, 4 }) do n = n + 1 end
    return n
end)
P("ipairs with __index", function()
    local n = 0
    for _ in ipairs(setmetatable({}, { __index = function(_, i) if i <= 3 then return i end end })) do n = n + 1 end
    return n
end)
P("#{1,2,3}", function() return #{ 1, 2, 3 } end)
P("#{1,2,nil,4}", function() return #{ 1, 2, nil, 4 } end)
P("#{nil,nil,3}", function() return #{ nil, nil, 3 } end)
P("#{1,nil}", function() return #{ 1, nil } end)
P("#{nil}", function() return #{ nil } end)
P("#{n=3}", function() return #{ n = 3 } end)
P("# after t[1],t[2],t[4] assigned", function() local t = {} t[1] = 1 t[2] = 2 t[4] = 4 return #t end)
P("# after t[3],t[2],t[1] assigned", function() local t = {} t[3] = 1 t[2] = 1 t[1] = 1 return #t end)
P("# after t[5]=1 only", function() local t = {} t[5] = 1 return #t end)
P("# after removing last", function() local t = { 1, 2, 3 } t[3] = nil return #t end)
P("# after removing middle", function() local t = { 1, 2, 3 } t[2] = nil return #t end)
P("# of 10 then holes", function()
    local t = {}
    for i = 1, 10 do t[i] = i end
    t[5] = nil t[10] = nil
    return #t
end)
P("# of string with embedded zero", function() return #"a\0b" end)
P("#'' ", function() return #"" end)
P("table.getn", function() if not table.getn then return "absent" end return table.getn({ 1, 2, 3 }) end)
P("table.maxn", function() if not table.maxn then return "absent" end return table.maxn({ 1, 2, [10] = 3 }) end)
P("table.insert append", function() local t = { 1, 2 } table.insert(t, 3) return table.concat(t, ",") end)
P("table.insert at pos", function() local t = { 1, 2 } table.insert(t, 1, 0) return table.concat(t, ",") end)
P("table.insert pos out of range", function() local t = { 1, 2 } table.insert(t, 9, 0) return table.concat(t, ","), #t end)
P("table.insert nil value", function() local t = { 1, 2 } table.insert(t, nil) return #t end)
P("table.insert wrong arg count", function() local t = { 1, 2 } table.insert(t, 1, 2, 3) return #t end)
P("table.remove last", function() local t = { 1, 2, 3 } return table.remove(t), #t end)
P("table.remove pos", function() local t = { 1, 2, 3 } return table.remove(t, 1), table.concat(t, ",") end)
P("table.remove empty", function() local t = {} return table.remove(t), #t end)
P("table.remove pos past end", function() local t = { 1, 2, 3 } return table.remove(t, 5), #t end)
P("table.remove pos #t+1", function() local t = { 1, 2, 3 } return table.remove(t, 4), #t end)
P("select('#', nil, nil)", function() return select("#", nil, nil) end)
P("select('#')", function() return select("#") end)
P("select(2, 'a','b','c')", function() return select(2, "a", "b", "c") end)
P("select(-1, 'a','b','c')", function() return select(-1, "a", "b", "c") end)
P("select(0, 'a')", function() return select(0, "a") end)
P("select(5, 'a')", function() return select(5, "a") end)
P("unpack count with holes", function() return select("#", unpack({ 1, nil, 3 })) end)
P("unpack explicit range", function() return select("#", unpack({ 1, 2 }, 1, 4)) end)
P("{...} count", function() local function f(...) return #{ ... }, select("#", ...) end return f(1, nil, 3, nil) end)
P("table.sort numbers", function() local t = { 5, 2, 8, 1, 9, 3 } table.sort(t) return table.concat(t, ",") end)
P("table.sort strings", function() local t = { "b", "B", "a", "A", "10", "9", "_" } table.sort(t) return table.concat(t, ",") end)
P("table.sort descending", function() local t = { 5, 2, 8, 1 } table.sort(t, function(a, b) return a > b end) return table.concat(t, ",") end)
P("table.sort stability (equal keys)", function()
    local t = {}
    for i = 1, 12 do t[i] = { k = i % 3, id = i } end
    table.sort(t, function(a, b) return a.k < b.k end)
    local o = {}
    for i = 1, 12 do o[i] = t[i].k .. ":" .. t[i].id end
    return table.concat(o, " ")
end)
P("table.sort stability 40 equal-ish", function()
    local t = {}
    for i = 1, 40 do t[i] = { k = i % 4, id = i } end
    table.sort(t, function(a, b) return a.k < b.k end)
    local o = {}
    for i = 1, 40 do o[i] = t[i].id end
    return table.concat(o, ",")
end)
P("table.sort comparator always true", function()
    local t = { 3, 1, 2, 5, 4, 9, 8, 7, 6, 10, 12, 11 }
    table.sort(t, function() return true end)
    return "no-error"
end)
P("table.sort comparator <=", function()
    local t = { 3, 1, 2, 3, 1, 2, 3, 1, 2, 3, 1, 2 }
    table.sort(t, function(a, b) return a <= b end)
    return table.concat(t, ",")
end)
P("table.sort mixed types", function() local t = { 1, "a", 2 } table.sort(t) return "no-error" end)
P("table.sort comparator erroring", function() local t = { 1, 2, 3 } table.sort(t, function() error("cmp") end) return "no-error" end)
P("table.sort with nil hole", function() local t = { 3, 1, nil, 2 } table.sort(t) return #t end)
P("table.sort comparator arg count", function()
    local n = 0
    local t = { 3, 1, 2 }
    table.sort(t, function(a, b, c) if c ~= nil then n = n + 1 end return a < b end)
    return n
end)
P("table.sort 3 elements call count", function()
    local n = 0
    local t = { 3, 1, 2 }
    table.sort(t, function(a, b) n = n + 1 return a < b end)
    return n
end)
P("table.sort 20 elements call count", function()
    local n = 0
    local t = { 17, 3, 9, 20, 1, 14, 6, 11, 2, 19, 5, 13, 8, 16, 4, 12, 7, 18, 10, 15 }
    table.sort(t, function(a, b) n = n + 1 return a < b end)
    return n
end)
P("table.foreach", function() if not table.foreach then return "absent" end local n = 0 table.foreach({ 1, 2 }, function() n = n + 1 end) return n end)
P("table.pack", function() if not table.pack then return "absent" end return table.pack(1, 2, 3).n end)
P("table.unpack", function() if not table.unpack then return "absent" end return table.unpack({ 1, 2, 3 }) end)
P("unpack", function() return unpack({ 1, 2, 3 }) end)
P("rawlen", function() if not rawlen then return "absent" end return rawlen({ 1, 2 }) end)

----------------------------------------------------------------------------------------------------------
-- 5. strings and patterns
----------------------------------------------------------------------------------------------------------
P("find 'o w'", function() return ("hello world"):find("o w") end)
P("find pattern with captures", function() return ("key=value"):find("(%w+)=(%w+)") end)
P("find plain", function() return ("a.b"):find(".", 1, true) end)
P("find init negative", function() return ("hello"):find("l", -2) end)
P("find empty pattern", function() return ("abc"):find("") end)
P("find empty at end", function() return ("abc"):find("", 10) end)
P("find %b()", function() return ("f(a(b)c)d"):find("%b()") end)
P("find frontier %f", function() return ("THE (quick) fox"):find("%f[%a]%a+%f[%A]") end)
P("find anchor ^", function() return ("hello"):find("^h"), ("hello"):find("^e") end)
P("find %s+", function() return ("a  b"):find("%s+") end)
P("find character class ranges", function() return ("abc123"):find("[%d]+") end)
P("find with ^ in set", function() return ("abc123"):find("[^%a]+") end)
P("find - lazy", function() return ("<a><b>"):find("<.->") end)
P("find %1 backref", function() return ("abab"):find("(ab)%1") end)
P("find nonexistent", function() return ("abc"):find("x") end)
P("match capture", function() return ("2024-05-06"):match("(%d+)-(%d+)-(%d+)") end)
P("match position capture", function() return ("abc"):match("()b()") end)
P("match no capture returns whole", function() return ("abc123"):match("%d+") end)
P("gsub string repl", function() return ("hello world"):gsub("o", "0") end)
P("gsub with %1", function() return ("abc"):gsub("(b)", "[%1]") end)
P("gsub %0", function() return ("abc"):gsub("b", "[%0]") end)
P("gsub with function", function() return ("a1b2"):gsub("%d", function(d) return d * 2 end) end)
P("gsub with table", function() return ("$a $b"):gsub("%$(%w+)", { a = "A" }) end)
P("gsub with limit", function() return ("aaa"):gsub("a", "b", 2) end)
P("gsub empty pattern", function() return ("abc"):gsub("", "-") end)
P("gsub anchored", function() return ("aaa"):gsub("^a", "b") end)
P("gsub bad %2 in repl", function() return ("abc"):gsub("b", "%2") end)
P("gsub repl ends with %", function() return ("abc"):gsub("b", "%") end)
P("gsub function returning false", function() return ("abc"):gsub("b", function() return false end) end)
P("gsub function returning number", function() return ("abc"):gsub("b", function() return 5 end) end)
P("gmatch words", function()
    local o = {}
    for w in ("one two  three"):gmatch("%a+") do o[#o + 1] = w end
    return table.concat(o, ",")
end)
P("gmatch captures", function()
    local o = {}
    for k, v in ("a=1,b=2"):gmatch("(%w+)=(%w+)") do o[#o + 1] = k .. v end
    return table.concat(o, ",")
end)
-- Both loops are capped: a gmatch that never ends (seen in the game's VM) would otherwise exhaust the heap.
P("gmatch empty matches [^,]* (first 12)", function()
    local o = {}
    for w in ("a,,b"):gmatch("[^,]*") do
        o[#o + 1] = "<" .. w .. ">"
        if #o >= 12 then break end
    end
    return table.concat(o, "")
end)
P("gmatch with anchor (first 6)", function()
    local n = 0
    for _ in ("aaa"):gmatch("^a") do
        n = n + 1
        if n >= 6 then break end
    end
    return n
end)
P("string.rep", function() return ("ab"):rep(3) end)
P("string.rep 0 and negative", function() return "[" .. ("ab"):rep(0) .. "][" .. ("ab"):rep(-1) .. "]" end)
P("string.rep with sep", function() return ("ab"):rep(3, ",") end)
P("string.sub variants", function() return ("hello"):sub(2, 4), ("hello"):sub(-3), ("hello"):sub(0), ("hello"):sub(4, 2), ("hello"):sub(-100, 2), ("hello"):sub(2, 100) end)
P("string.sub non-integer index", function() return ("hello"):sub(1.5, 3.7) end)
P("string.byte/char", function() return ("ABC"):byte(1, -1) end)
P("string.byte empty", function() return ("ABC"):byte(10) end)
P("string.char", function() return string.char(72, 105) end)
P("string.char 256", function() return #string.char(256) end)
P("string.upper/lower", function() return ("MiXed"):upper(), ("MiXed"):lower() end)
P("string.upper non-ascii", function() return ("\195\169"):upper() == "\195\169" end)
P("string.reverse", function() return ("abc"):reverse() end)
P("string.len embedded zero", function() return string.len("a\0b") end)
P("#'\\195\\169'", function() return #"\195\169" end)
P("string.byte of 'e acute' bytes", function() return ("\195\169"):byte(1, -1) end)
P("string.sub of 'e acute'", function() return #("\195\169"):sub(1, 1) end)
P("string.format('%q') roundtrip", function() return string.format("%q", "a\0b") end)
P("string index via method", function() return ("x"):len(), #("abc") end)
P("string indexing s[1]", function() local s = "abc" return s[1] end)
P("getmetatable('').__index == string", function() return getmetatable("").__index == string end)
P("string comparison embedded", function() return "a\0b" < "a\0c", "a\0" == "a" end)
P("string.len(123)", function() return string.len(123) end)
P("('x'):rep(3) number arg string", function() return ("x"):rep("3") end)
P("string.find(nil)", function() return string.find(nil, "a") end)
P("string.gsub malformed pattern", function() return string.gsub("abc", "[a", "") end)
P("string.gsub pattern ending in %", function() return string.gsub("abc", "%", "") end)
P("string.match with too many captures", function()
    return select("#", string.match("abcdefghijklmnopqrstuvwxyzabcdefghij", string.rep("(.)", 33)))
end)
P("string.find with special %z", function() return ("a\0b"):find("%z") end)
P("string.lower on number", function() return string.lower(5) end)
P("tostring(12):rep", function() return tostring(12):rep(2) end)

----------------------------------------------------------------------------------------------------------
-- 6. math
----------------------------------------------------------------------------------------------------------
P("math.floor/ceil", function() return math.floor(-3.5), math.ceil(-3.5), math.floor(3.5), math.ceil(3.2) end)
P("math.floor(string)", function() return math.floor("3.7") end)
P("math.max/min", function() return math.max(1, 2.5, -1), math.min(1, 2.5, -1) end)
P("math.max()", function() return math.max() end)
P("math.max(nan)", function() return tostring(math.max(ZERO / ZERO, 1)), tostring(math.max(1, ZERO / ZERO)) end)
P("math.fmod", function() return math.fmod(7, 3), math.fmod(-7, 3), math.fmod(7, -3), math.fmod(5.5, 2) end)
P("math.fmod(1,0)", function() return tostring(math.fmod(1, 0)) end)
P("math.modf", function() return math.modf(-3.5) end)
P("math.modf(inf)", function() return math.modf(1 / 0) end)
P("math.sqrt/exp/log", function() return math.sqrt(16), math.exp(0), math.log(math.exp(1)) end)
P("math.log(8,2)", function() return math.log(8, 2) end)
P("math.log(0)", function() return tostring(math.log(0)) end)
P("math.log10", function() if not math.log10 then return "absent" end return math.log10(1000) end)
P("math.pow", function() if not math.pow then return "absent" end return math.pow(2, 10) end)
P("math.atan2", function() if not math.atan2 then return "absent" end return math.atan2(1, 1) end)
P("math.sin(1) precision", function() return string.format("%.17g", math.sin(1)) end)
P("math.cos(1) precision", function() return string.format("%.17g", math.cos(1)) end)
P("math.tan(1) precision", function() return string.format("%.17g", math.tan(1)) end)
P("math.exp(1) precision", function() return string.format("%.17g", math.exp(1)) end)
P("math.log(10) precision", function() return string.format("%.17g", math.log(10)) end)
P("2^0.5 precision", function() return string.format("%.17g", 2 ^ 0.5) end)
P("math.atan(1) precision", function() return string.format("%.17g", math.atan(1)) end)
P("math.deg/rad", function() return math.deg(math.pi), math.rad(180) end)
P("math.abs", function() return math.abs(-5), math.abs(-5.5), math.abs("-3") end)
P("math.tointeger", function() if not math.tointeger then return "absent" end return math.tointeger(3.0) end)
P("math.type", function() if not math.type then return "absent" end return math.type(1) end)
P("math.random float range", function() math.randomseed(1) local r = math.random() return r >= 0 and r < 1 end)
P("math.random(10) range", function() math.randomseed(1) local ok = true for _ = 1, 200 do local r = math.random(10) if r < 1 or r > 10 or r ~= math.floor(r) then ok = false end end return ok end)
P("math.random(0)", function() return math.random(0) end)
P("math.random(5,1)", function() return math.random(5, 1) end)
P("math.random(1.5)", function() return math.random(1.5) end)
P("math.randomseed(42) then 3 draws", function()
    math.randomseed(42)
    return math.random(100), math.random(100), math.random(100)
end)
P("math.randomseed(42) float draw", function() math.randomseed(42) return string.format("%.6f", math.random()) end)
P("math.randomseed same seed repeats", function()
    math.randomseed(7) local a = math.random(1000)
    math.randomseed(7) local b = math.random(1000)
    return a == b
end)
P("math.random(3) distribution of 3000", function()
    math.randomseed(5)
    local c = { 0, 0, 0 }
    for _ = 1, 3000 do local r = math.random(3) c[r] = c[r] + 1 end
    return c[1] > 800 and c[2] > 800 and c[3] > 800
end)

----------------------------------------------------------------------------------------------------------
-- 7. globals and libraries
----------------------------------------------------------------------------------------------------------
local candidates = { "bit", "bit32", "jit", "ffi", "utf8", "goto", "arg", "_ENV", "table.pack", "table.unpack", "table.move",
    "table.getn", "table.maxn", "table.foreach", "table.foreachi", "table.setn", "table.clear", "table.new", "math.pow",
    "math.mod", "math.log10", "math.atan2", "math.cosh", "math.ldexp", "math.frexp", "math.tointeger", "math.type",
    "string.gfind", "string.pack", "string.unpack", "string.split", "string.trim", "string.startswith", "string.contains",
    "string.buffer", "string.dump", "os.execute", "os.exit", "os.remove", "os.rename", "os.tmpname", "os.getenv",
    "os.setlocale", "os.time", "os.date", "os.clock", "os.difftime", "io.open", "io.popen", "io.read", "io.write",
    "io.lines", "io.stdout", "io.tmpfile", "package.loaded", "package.path", "package.preload", "package.loadlib",
    "package.cpath", "package.searchers", "package.loaders", "package.seeall", "debug.traceback", "debug.getinfo",
    "debug.sethook", "debug.getlocal", "coroutine.isyieldable", "coroutine.running", "coroutine.close",
    "coroutine.wrap", "setfenv", "getfenv", "loadstring", "load", "loadfile", "dofile", "unpack", "module", "require",
    "newproxy", "rawlen", "rawequal", "gcinfo", "collectgarbage", "xpcall", "pcall", "error", "assert", "select",
    "print", "tostring", "tonumber", "ipairs", "pairs", "next", "rawget", "rawset", "getmetatable", "setmetatable",
    "type", "_G", "_VERSION", "string.format", "string.gmatch", "string.rep", "string.len", "table.sort",
    "math.max", "math.min", "math.random", "ipairs", "string.match", "string.find", "string.gsub" }
local function lookup(path)
    local v = _G
    for part in string.gmatch(path, "[^.]+") do
        if type(v) ~= "table" then return nil end
        v = v[part]
    end
    return v
end
local seenPath = {}
for _, path in ipairs(candidates) do
    if not seenPath[path] then
        seenPath[path] = true
        P("type(" .. path .. ")", function() return type(lookup(path)) end)
    end
end
P("_VERSION", function() return _VERSION end)
P("_G._G == _G", function() return _G._G == _G end)
P("getfenv(0) == _G", function() if not getfenv then return "absent" end return getfenv(0) == _G end)
P("getfenv(1) == _G", function() if not getfenv then return "absent" end return getfenv(1) == _G end)
P("setfenv works on function", function()
    if not setfenv then return "absent" end
    local function f() return x end
    setfenv(f, { x = 5 })
    return f()
end)
P("libs: string extras", function() return extras(string, { "byte", "char", "dump", "find", "format", "gmatch", "gsub", "len", "lower", "match", "rep", "reverse", "sub", "upper" }) end)
P("libs: string missing", function() return missing(string, { "byte", "char", "dump", "find", "format", "gmatch", "gsub", "len", "lower", "match", "rep", "reverse", "sub", "upper" }) end)
P("libs: table extras", function() return extras(table, { "concat", "insert", "maxn", "remove", "sort", "getn", "foreach", "foreachi", "setn" }) end)
P("libs: table missing", function() return missing(table, { "concat", "insert", "maxn", "remove", "sort" }) end)
P("libs: math extras", function() return extras(math, { "abs", "acos", "asin", "atan", "atan2", "ceil", "cos", "cosh", "deg", "exp", "floor", "fmod", "frexp", "huge", "ldexp", "log", "log10", "max", "min", "modf", "pi", "pow", "rad", "random", "randomseed", "sin", "sinh", "sqrt", "tan", "tanh" }) end)
P("libs: math missing", function() return missing(math, { "abs", "acos", "asin", "atan", "atan2", "ceil", "cos", "cosh", "deg", "exp", "floor", "fmod", "frexp", "huge", "ldexp", "log", "log10", "max", "min", "modf", "pi", "pow", "rad", "random", "randomseed", "sin", "sinh", "sqrt", "tan", "tanh" }) end)
P("libs: os extras", function() return extras(os, { "clock", "date", "difftime", "execute", "exit", "getenv", "remove", "rename", "setlocale", "time", "tmpname" }) end)
P("libs: os missing", function() return missing(os, { "clock", "date", "difftime", "execute", "exit", "getenv", "remove", "rename", "setlocale", "time", "tmpname" }) end)
P("libs: io extras", function() return extras(io, { "close", "flush", "input", "lines", "open", "output", "popen", "read", "stderr", "stdin", "stdout", "tmpfile", "type", "write" }) end)
P("libs: io missing", function() return missing(io, { "close", "flush", "input", "lines", "open", "output", "popen", "read", "stderr", "stdin", "stdout", "tmpfile", "type", "write" }) end)
P("libs: coroutine extras", function() return extras(coroutine, { "create", "resume", "running", "status", "wrap", "yield" }) end)
P("libs: coroutine missing", function() return missing(coroutine, { "create", "resume", "running", "status", "wrap", "yield" }) end)
P("libs: debug extras", function() return extras(debug, { "debug", "getfenv", "gethook", "getinfo", "getlocal", "getmetatable", "getregistry", "getupvalue", "setfenv", "sethook", "setlocal", "setmetatable", "setupvalue", "traceback" }) end)
P("libs: debug missing", function() return missing(debug, { "getinfo", "traceback", "sethook", "getlocal" }) end)
P("libs: package extras", function() return extras(package, { "cpath", "loaded", "loaders", "loadlib", "path", "preload", "seeall" }) end)
P("libs: base missing", function()
    return missing(_G, { "assert", "collectgarbage", "dofile", "error", "getfenv", "getmetatable", "ipairs", "load", "loadfile", "loadstring", "next", "pairs", "pcall", "print", "rawequal", "rawget", "rawset", "require", "select", "setfenv", "setmetatable", "tonumber", "tostring", "type", "unpack", "xpcall", "_G", "_VERSION", "string", "table", "math", "os", "io", "coroutine", "debug", "package" })
end)
P("libs: base extras among a fixed candidate list", function()
    local seen = {}
    for _, n in ipairs({ "bit", "bit32", "jit", "ffi", "utf8", "newproxy", "gcinfo", "module", "rawlen", "arg", "_ENV", "goto" }) do
        if rawget(_G, n) ~= nil then seen[#seen + 1] = n end
    end
    return "[" .. table.concat(seen, ",") .. "]"
end)
P("bit.band/bor/bxor", function()
    if not bit then return "absent" end
    return bit.band(0xFF, 0x0F), bit.bor(1, 2), bit.bxor(3, 1), bit.lshift(1, 4), bit.rshift(256, 4), bit.bnot(0)
end)
P("bit.tobit(2^32+5)", function() if not bit then return "absent" end return bit.tobit(2 ^ 32 + 5) end)
P("bit.band wraps at 32 bits", function() if not bit then return "absent" end return bit.band(4294967295, 4294967295) end)
P("bit32.band", function() if not bit32 then return "absent" end return bit32.band(0xFF, 0x0F) end)
P("collectgarbage('count') type", function() return type(collectgarbage("count")) end)
P("collectgarbage() result", function() return collectgarbage() end)
P("os.time() type", function() return type(os.time()) end)
P("os.time{...}", function() return os.time({ year = 2020, month = 1, day = 1, hour = 12 }) end)
P("os.date('%Y', 0)", function() return os.date("!%Y-%m-%d %H:%M:%S", 0) end)
P("os.date('*t')", function() return type(os.date("*t", 0)) end)
P("os.clock() type", function() return type(os.clock()) end)
P("os.getenv('PATH') type", function() return type(os.getenv("PATH")) end)
P("os.execute call", function() return type(os.execute) end)
P("io.open type", function() return type(io.open) end)
P("io.write call", function() return type(io.write) end)
P("require nonexistent module", function() return require("pzr_no_such_module_xyz") end)
P("require nonexistent module (pcall true)", function() return pcall(require, "pzr_no_such_module_xyz") end)
P("require nonexistent module, nested path", function() return pcall(require, "pzr_no/such/module") end)
P("require with .lua suffix", function() return pcall(require, "pzr_no_such_module_xyz.lua") end)
P("require nil", function() return pcall(require, nil) end)
P("require of own shared file", function() return pcall(require, "PzrLuaVm") end)
P("require same module twice identical result", function()
    local a = require("PzrOrder/aa")
    local b = require("PzrOrder/aa")
    return a == b, type(a)
end)
P("require different case of loaded module", function()
    local before = #(PzrOrderLog or {})
    local ok, r = pcall(require, "pzrorder/AA")
    return ok, type(r), #(PzrOrderLog or {}) - before
end)
P("require different case 2", function()
    local before = #(PzrOrderLog or {})
    local ok, r = pcall(require, "PZRORDER/aa")
    return ok, type(r), #(PzrOrderLog or {}) - before
end)
P("require path with backslash", function() return pcall(require, "PzrOrder\\aa") end)
P("require path with leading slash", function() return pcall(require, "/PzrOrder/aa") end)
P("require path with dots", function() return pcall(require, "PzrOrder.aa") end)
P("require does not rerun file", function()
    local before = #(PzrOrderLog or {})
    pcall(require, "PzrOrder/aa")
    return #(PzrOrderLog or {}) - before
end)
P("require of shipped shared module, exact case", function() return pcall(require, "Fluids/ISFluidUtil") end)
P("require of shipped shared module, other case", function()
    local before = collectgarbage("count")
    local ok, r = pcall(require, "fluids/isfluidutil")
    return ok, type(r)
end)
P("require of shipped shared module, other case 2", function() return pcall(require, "FLUIDS/ISFLUIDUTIL") end)
P("shipped syntax-case global defined (ISFluidEmptyAction)", function() return type(ISFluidEmptyAction) end)
P("shipped neighbour global defined (ISFluidTransferAction)", function() return type(ISFluidTransferAction) end)
P("shipped global from Foraging dir (ISZoneDisplay)", function() return type(ISZoneDisplay) end)

----------------------------------------------------------------------------------------------------------
-- 8. syntax (each compiled from a string)
----------------------------------------------------------------------------------------------------------
C("syntax: goto and label", "goto x ::x::")
C("syntax: label only", "::x::")
C("syntax: hex escape \\x41", "return '\\x41'")
C("syntax: unknown escape \\q", "return '\\q'")
C("syntax: escape \\z", "return 'a\\z b'")
C("syntax: escape \\u{41}", "return '\\u{41}'")
C("syntax: decimal escape \\065", "return '\\065'")
C("syntax: decimal escape \\400", "return '\\400'")
C("syntax: escape \\a\\b\\f\\v", "return '\\a\\b\\f\\v'")
C("syntax: backslash-newline in string", "return 'a\\\nb'")
C("syntax: raw newline in string", "return 'a\nb'")
E("value: unknown escape \\q", "return '\\q'")
E("value: backslash-newline", "return 'a\\\nb'")
E("value: \\065", "return '\\065'")
E("value: \\x41", "return '\\x41'")
E("value: long string leading newline", "return [[\nab]]")
E("value: long string level 1", "return [=[a]]b]=]")
E("value: long string CRLF", "return [[a\r\nb]]")
C("syntax: nested [[ ]]", "return [[a[[b]]c]]")
C("syntax: long comment", "--[[ x ]] return 1")
C("syntax: long comment level 1", "--[==[ x ]==] return 1")
C("syntax: comment at EOF without newline", "return 1 -- x")
C("syntax: number 1.5f", "return 1.5f")
C("syntax: number 1f", "return 1f")
C("syntax: number 1.5F", "return 1.5F")
C("syntax: number 1d", "return 1d")
C("syntax: number 1L", "return 1L")
C("syntax: number 1ULL", "return 1ULL")
C("syntax: number 0b1", "return 0b1")
C("syntax: number 0x10", "return 0x10")
C("syntax: number 0xA.8p1", "return 0xA.8p1")
C("syntax: number 1_000", "return 1_000")
C("syntax: number .5", "return .5")
C("syntax: number 5.", "return 5.")
C("syntax: number 1e", "return 1e")
C("syntax: number 1e+", "return 1e+")
C("syntax: number 0x", "return 0x")
C("syntax: number 08", "return 08")
C("syntax: number 1..2", "return 1..2")
C("syntax: number 1 .. 2", "return 1 .. 2")
E("value: number 1.5f", "return 1.5f")
E("value: number 1f", "return 1f")
E("value: number 08", "return 08")
E("value: number 0xA.8p1", "return 0xA.8p1")
E("value: number 1e2", "return 1e2")
E("value: type of 1.0f", "return type(1.0f)")
C("syntax: integer division //", "return 7 // 2")
C("syntax: !=", "return 1 != 2")
C("syntax: +=", "local a = 1 a += 1")
C("syntax: continue", "for i = 1, 2 do continue end")
C("syntax: bitwise &", "return 1 & 2")
C("syntax: bitwise ~", "return ~1")
C("syntax: <const>", "local x <const> = 1")
C("syntax: ambiguous call across newline", "local f = print\nf\n(1)")
C("syntax: return not last", "return 1 print(1)")
C("syntax: break not last", "while true do break print(1) end")
C("syntax: break outside loop", "break")
C("syntax: empty statement ;", "local a = 1; ; return a")
C("syntax: ... in main chunk", "return ...")
C("syntax: ... in non-vararg function", "local function f() return ... end")
C("syntax: method call on string literal", "return ('x'):len()")
C("syntax: call with string literal", "local f = print f'x'")
C("syntax: call with table literal", "local f = print f{1}")
C("syntax: unicode identifier", "local \195\169 = 1")
C("syntax: shebang line", "#!/usr/bin/lua\nreturn 1")
C("syntax: keyword as field name t.end", "local t = {} return t.end")
C("syntax: keyword as field name t.goto", "local t = {} return t.goto")
C("syntax: goto as identifier", "local goto = 1")
C("syntax: nested function depth 100", string.rep("(function() return ", 100) .. "1" .. string.rep(" end)()", 100))
C("syntax: 300 locals", (function() local o = {} for i = 1, 300 do o[i] = "local a" .. i .. " = 1" end return table.concat(o, "\n") end)())
E("value: operator precedence -2^2", "return -2^2")
E("value: operator precedence not 1 == 2", "return not 1 == 2")
E("value: concat right assoc", "return 1 .. 2 .. 3")
E("value: comparison chain error", "return 1 < 2 < 3")
E("value: and/or", "return nil and 1, false or 2, 0 and 1, '' or 2")
E("value: multiple assignment evaluation order", "local i = 1 local a = {} i, a[i] = i + 1, 20 return i, a[1], a[2]")
E("value: method definition", "local t = {} function t:m() return self == t end return t:m()")
E("value: vararg select", "local function f(...) return select('#', ...) end return f(nil, nil)")
E("value: integer literal 9007199254740993", "return 9007199254740993")
E("value: 0x7FFFFFFF + 1", "return 0x7FFFFFFF + 1")
E("value: string literal with \\0", "return #'a\\0b'")

----------------------------------------------------------------------------------------------------------
-- 9. metatables
----------------------------------------------------------------------------------------------------------
P("__index chain", function()
    local a = { x = 1 }
    local b = setmetatable({}, { __index = a })
    local c = setmetatable({}, { __index = b })
    return c.x
end)
P("__newindex", function()
    local log = {}
    local t = setmetatable({}, { __newindex = function(_, k, v) log[#log + 1] = k .. "=" .. tostring(v) end })
    t.a = 1
    t.a = 2
    return table.concat(log, ",")
end)
P("__call", function() return setmetatable({}, { __call = function(_, a) return a end })(5) end)
P("__eq different tables", function()
    local mt = { __eq = function() return true end }
    return setmetatable({}, mt) == setmetatable({}, mt)
end)
P("__eq table vs number", function()
    return setmetatable({}, { __eq = function() return true end }) == 1
end)
P("__eq different metatables same function", function()
    local f = function() return true end
    return setmetatable({}, { __eq = f }) == setmetatable({}, { __eq = f })
end)
P("__lt", function() local mt = { __lt = function() return true end } return setmetatable({}, mt) < setmetatable({}, mt) end)
P("__le falls back to __lt", function()
    local mt = { __lt = function() return true end }
    return setmetatable({}, mt) <= setmetatable({}, mt)
end)
P("__lt mixed number and table", function()
    return setmetatable({}, { __lt = function() return true end }) < 1
end)
P("__len on table", function() return #setmetatable({}, { __len = function() return 7 end }) end)
P("__len on userdata-like (proxy)", function()
    if not newproxy then return "no-newproxy" end
    return type(newproxy(true))
end)
P("__unm", function() return -setmetatable({}, { __unm = function() return "neg" end }) end)
P("__add mixed", function() return setmetatable({}, { __add = function() return "add" end }) + 1 end)
P("__mod", function() return setmetatable({}, { __mod = function() return "mod" end }) % 2 end)
P("__concat left string", function() return "a" .. setmetatable({}, { __concat = function() return "cc" end }) end)
P("__metatable field", function() local t = setmetatable({}, { __metatable = "locked" }) return getmetatable(t) end)
P("setmetatable on protected", function()
    local t = setmetatable({}, { __metatable = "locked" })
    setmetatable(t, {})
    return "no-error"
end)
P("__pairs honoured", function()
    local n = 0
    for _ in pairs(setmetatable({}, { __pairs = function() return function() end end })) do n = n + 1 end
    return "iterations=" .. n
end)
P("__ipairs honoured", function()
    local n = 0
    for _ in ipairs(setmetatable({}, { __ipairs = function() return function() end end })) do n = n + 1 end
    return "iterations=" .. n
end)
P("__index on string via string table", function() string.pzrProbe = function() return "ok" end local r = ("x"):pzrProbe() string.pzrProbe = nil return r end)
P("__gc on table accepted", function() setmetatable({}, { __gc = function() end }) return "ok" end)
P("__mode weak table accepted", function() setmetatable({}, { __mode = "k" }) return "ok" end)
P("rawequal/rawget/rawset", function()
    local t = setmetatable({}, { __index = function() return 1 end })
    return rawget(t, "x"), rawequal(t, t), rawset(t, "y", 2) == t
end)
P("getmetatable of number", function() return getmetatable(1) end)
P("setmetatable non-table", function() return setmetatable(1, {}) end)
P("setmetatable returns table", function() local t = {} return setmetatable(t, nil) == t end)
P("nan as table key", function() local t = {} t[ZERO / ZERO] = 1 return "no-error" end)
P("nil as table key", function() local t = {} t[nil] = 1 return "no-error" end)
P("float key normalisation", function() local t = {} t[1.0] = "a" return t[1], next(t) end)
P("string key vs number key", function() local t = {} t["1"] = "s" t[1] = "n" return t["1"], t[1] end)
P("negative zero key", function() local t = {} t[0] = "z" return t[-0] end)

----------------------------------------------------------------------------------------------------------
-- 10. errors, pcall, coroutines, closures
----------------------------------------------------------------------------------------------------------
P("error with string", function() error("msg") end)
P("error level 0", function() error("msg", 0) end)
P("error level 2", function() error("msg", 2) end)
P("error with table", function() local ok, e = pcall(error, { code = 7 }) return ok, type(e), e.code end)
P("error with nil", function() local ok, e = pcall(error) return ok, e end)
P("error with number", function() local ok, e = pcall(error, 42) return ok, type(e), e end)
P("pcall returns", function() return pcall(function() return 1, 2, 3 end) end)
P("pcall non-function", function() return pcall(5) end)
P("pcall with extra args", function() return pcall(function(a, b) return a + b end, 1, 2) end)
P("xpcall with handler", function() return xpcall(function() error("x", 0) end, function(m) return "H:" .. tostring(m) end) end)
P("xpcall with args", function() return xpcall(function(a) return a end, function() return "h" end, 7) end)
P("xpcall handler gets traceback type", function()
    local ok, r = xpcall(function() error("x") end, function(m) return type(debug) == "table" and type(debug.traceback) or "no-debug" end)
    return r
end)
P("assert false message", function() assert(false, "amsg") end)
P("assert false no message", function() assert(false) end)
P("assert returns args", function() return assert(1, 2, 3) end)
P("assert nil with table message", function() local ok, e = pcall(assert, false, { 1 }) return type(e) end)
P("call nil global", function() pzrNoSuchGlobal() end)
P("call nil field", function() local t = {} t.x() end)
P("index nil local", function() local t = nil return t.x end)
P("index nil field", function() local t = {} return t.x.y end)
P("index number", function() local n = 5 return n.x end)
P("arith on table", function() return {} + 1 end)
P("compare number with nil", function() return 1 < nil end)
P("compare table with table", function() return {} < {} end)
P("compare string with number", function() return "a" < 1 end)
P("concat boolean", function() return "a" .. true end)
P("stack overflow caught", function()
    local function f() return 1 + f() end
    local ok, e = pcall(f)
    return ok
end)
P("deep recursion 190", function() local function f(n) if n == 0 then return 0 end return 1 + f(n - 1) end return f(190) end)
P("deep recursion 5000", function() local function f(n) if n == 0 then return 0 end return 1 + f(n - 1) end return f(5000) end)
P("tail calls 20000", function() local function f(n) if n == 0 then return "done" end return f(n - 1) end return f(20000) end)
P("coroutine basic", function()
    local co = coroutine.create(function(a) local b = coroutine.yield(a + 1) return b * 2 end)
    local _, x = coroutine.resume(co, 1)
    local _, y = coroutine.resume(co, 10)
    return x, y, coroutine.status(co)
end)
P("coroutine resume dead", function()
    local co = coroutine.create(function() end)
    coroutine.resume(co)
    return coroutine.resume(co)
end)
P("coroutine.wrap error propagates", function()
    local f = coroutine.wrap(function() error("inside", 0) end)
    return f()
end)
P("coroutine.running in main", function() return type(coroutine.running()) end)
P("yield across pcall", function()
    local co = coroutine.create(function() pcall(function() coroutine.yield(1) end) return 2 end)
    local ok1, v1 = coroutine.resume(co)
    return ok1, v1, coroutine.status(co)
end)
P("yield from main", function() return coroutine.yield(1) end)
P("yield across metamethod", function()
    local co = coroutine.create(function()
        local t = setmetatable({}, { __index = function() return coroutine.yield(1) end })
        return t.x
    end)
    local ok, v = coroutine.resume(co)
    return ok, v
end)
P("yield inside table.sort comparator", function()
    local co = coroutine.create(function()
        table.sort({ 3, 2, 1 }, function(a, b) coroutine.yield() return a < b end)
    end)
    local ok = coroutine.resume(co)
    return ok
end)
P("coroutine.isyieldable", function() if not coroutine.isyieldable then return "absent" end return coroutine.isyieldable() end)
P("coroutine status values", function()
    local co
    co = coroutine.create(function() return coroutine.status(co) end)
    local before = coroutine.status(co)
    local _, inside = coroutine.resume(co)
    return before, inside, coroutine.status(co)
end)
P("closures capture per iteration", function()
    local fs = {}
    for i = 1, 3 do fs[i] = function() return i end end
    return fs[1](), fs[2](), fs[3]()
end)
P("closure shares upvalue", function()
    local function mk() local n = 0 return function() n = n + 1 return n end, function() return n end end
    local inc, get = mk()
    inc() inc()
    return get()
end)
P("vararg in table constructor mid", function() local function f(...) return #{ ..., "x" } end return f(1, 2, 3) end)
P("string key iteration with numeric-like strings", function() return keysOf({ ["1"] = 1, ["2"] = 2, ["10"] = 3, ["a"] = 4 }) end)
P("loadstring returns", function()
    local f, err = compile("return +")
    return type(f), type(err)
end)
P("loadstring with chunkname", function()
    local f, err = compile("error('x')", "=mychunk")
    local ok, e = pcall(f)
    return e
end)
P("loadstring syntax message shape (1.5f)", function()
    local f, err = compile("return 1.5f", "=c")
    return err
end)
P("loadstring syntax message shape (unknown escape)", function()
    local f, err = compile("return '\\q'", "=c")
    return err
end)
P("loadstring syntax message shape (goto)", function()
    local f, err = compile("goto x", "=c")
    return err
end)
P("loadstring env via setfenv", function()
    local f = compile("return y")
    if not setfenv then return "no-setfenv" end
    setfenv(f, { y = 9 })
    return f()
end)
P("loadstring with function reader", function()
    local parts = { "return ", "5" }
    local i = 0
    local f = load(function() i = i + 1 return parts[i] end)
    if not f then return "nil" end
    return f()
end)
P("load with string chunk", function() local f = load("return 6") if not f then return "nil" end return f() end)
P("dofile/loadfile type", function() return type(dofile), type(loadfile) end)
P("print is function", function() return type(print) end)
P("tostring(1e15) via print path equals tostring", function() return tostring(1e15) == "" .. 1e15 end)

----------------------------------------------------------------------------------------------------------
-- runner
----------------------------------------------------------------------------------------------------------
local function jsonString(s)
    local out = string.gsub(s, '[%c"\\\127-\255]', function(c)
        return string.format("\\u%04x", string.byte(c))
    end)
    return '"' .. out .. '"'
end

PzrLuaVm.jsonString = jsonString
PzrLuaVm.count = function() return #probes end
PzrLuaVm.name = function(i) return probes[i][1] end

-- Runs the probes from index `from` (default 1) and calls emit(index, name, resultString) for each. A probe
-- can take the whole host down in some VMs (an internal error that pcall cannot contain); the caller then
-- records that probe as aborted and calls run again from the next index.
PzrLuaVm.run = function(emit, from)
    for i = from or 1, #probes do
        local p = probes[i]
        local n, t = packed(pcall(p[2]))
        local text
        if t[1] then
            text = render(t, 2, n)
        else
            text = "error: " .. errText(t[2])
        end
        -- object addresses differ between runs; mask them so two runs of one VM compare equal
        text = string.gsub(text, "0x%x%x%x%x%x%x+", "0xADDR")
        text = string.gsub(text, "@%x%x%x%x%x%x+", "@ADDR")
        emit(i, p[1], text)
    end
end

-- One JSON line for a result; the same encoder is used by both hosts.
PzrLuaVm.jsonLine = function(scenario, i, name, text)
    return '{"scenario":' .. jsonString(scenario) .. ',"kind":"probe","sample":' .. i .. ',"name":' .. jsonString(name)
        .. ',"result":' .. jsonString(text) .. "}"
end
