-- Lua-Java bridge probe 14: what the game's pcall returns for each kind of error. Written for this project.
-- Uses the shared header (show, pack, T). P prints every result of pcall with its type, line breaks escaped.
local rawemit = emit
local function emit(line)
    for _ = 1, 8 do
        if pcall(rawemit, line) then return end
    end
end
local function esc(s) return (tostring(s):gsub("\n", "\\n"):gsub("\t", "\\t")) end
local function view(v)
    local t = type(v)
    if t == "string" then return "string(" .. #v .. "):" .. esc(string.sub(v, 1, 200)) end
    if t == "table" then return "table" end
    return t .. ":" .. esc(tostring(v))
end
local function P(label, fn, ...)
    local r = pack(pcall(fn, ...))
    local parts = {}
    for i = 1, r.n do parts[#parts + 1] = "[" .. i .. "]" .. view(r[i]) end
    emit(label .. " => n=" .. r.n .. " " .. table.concat(parts, " "))
    return r
end
local al = ArrayList.new()
al:add("a")

-- successes
P("ok no values", function() end)
P("ok one value", function() return 1 end)
P("ok three values", function() return 1, 2, 3 end)
P("ok nil value", function() return nil end)
P("ok pass args", function(a, b) return a, b end, "x", "y")
-- plain Lua errors
P("error string", function() error("boom") end)
P("error string level0", function() error("boom", 0) end)
P("error string level2", function() error("boom", 2) end)
P("error table", function() error({ code = 7 }) end)
P("error number", function() error(42) end)
P("error nil", function() error(nil) end)
P("error none", function() error() end)
P("error boolean", function() error(false) end)
P("error java value", function() error(al) end)
P("error function", function() error(print) end)
-- runtime errors
P("index nil local", function() local t = nil; return t.x end)
P("index nil field chain", function() local t = {}; return t.a.b end)
P("call nil local", function() local f = nil; f() end)
P("call undefined global", function() undefined_fn_xyz() end)
P("arith nil", function() local a; return a + 1 end)
P("arith string", function() return "a" + 1 end)
P("compare nil number", function() return nil < 1 end)
P("compare table table", function() return {} < {} end)
P("concat nil", function() return "a" .. nil end)
P("concat table", function() return "a" .. {} end)
P("length of number", function() return #5 end)
P("setfield on nil", function() local t; t.x = 1 end)
P("setfield on number", function() local n = 5; n.x = 1 end)
P("string.rep bad arg", function() return string.rep() end)
P("string.format bad", function() return string.format("%d", "x") end)
P("tostring none", function() return tostring() end)
P("assert false", function() assert(false) end)
P("assert message", function() assert(false, "amsg") end)
P("assert table", function() assert(nil, { k = 1 }) end)
P("tonumber bad base", function() return tonumber("1", 99) end)
P("setmetatable bad", function() setmetatable(1, {}) end)
P("unpack too many", function() return unpack({}, 1, 1e7) end)
P("error in metamethod", function()
    local t = setmetatable({}, { __index = function() error("inmeta") end })
    return t.x
end)
P("loadstring syntax error", function() return loadstring("x = = 1") end)
P("run loaded chunk error", function() local f = loadstring("error('inchunk')"); return f() end)
-- pcall forms
P("pcall of nil", nil)
P("pcall of number", 5)
P("pcall of table", {})
P("pcall of string", "x")
P("pcall of error builtin", error, "direct")
P("pcall of error builtin table", error, { 1 })
P("pcall of java method", al.get, al, 0)
P("pcall of java method fail", al.get, al, "zz")
P("pcall nested inner", function()
    local r = pack(pcall(function() error("inner") end))
    return r.n, r[1], r[2], r[3], r[4]
end)
P("pcall nested rethrow", function()
    local r = pack(pcall(function() error("inner") end))
    error(r[2], 0)
end)
P("pcall nested rethrow 4th", function()
    local r = pack(pcall(function() al:get("1") end))
    error(r[4], 0)
end)
-- xpcall
local function handler(m) return "H(" .. esc(m) .. ")" end
emit("type xpcall=" .. type(xpcall) .. " debug=" .. type(debug) .. " debug.traceback=" .. type(debug and debug.traceback) .. " select=" .. type(select) .. " coroutine.wrap=" .. type(coroutine and coroutine.wrap))
local function xp(label, fn)
    if type(xpcall) ~= "function" then return end
    local r = pack(xpcall(fn, handler))
    local parts = {}
    for i = 1, r.n do parts[#parts + 1] = "[" .. i .. "]" .. view(r[i]) end
    emit("xpcall " .. label .. " => n=" .. r.n .. " " .. table.concat(parts, " "))
end
xp("ok", function() return 1, 2 end)
xp("error string", function() error("boom") end)
xp("error table", function() error({ 1 }) end)
xp("index nil", function() local t; return t.x end)
xp("bridge arg", function() return al:get("1") end)
-- java exception inside a method (swallowed, E3)
P("java method exception", function() return al:get(99) end)
P("java static exception", function() return Integer.parseInt("x") end)
P("constructor exception", function() return ArrayList.new(-1) end)
-- bridge errors, last (they poison the argument pool, Q071)
P("bridge wrong count", function() return al:get() end)
P("bridge wrong self", function() return al.size() end)
P("bridge no implementation", function() return al:add() end)
P("bridge conversion single", function() return al:get("1") end)
P("bridge conversion overloaded", function() return Math.abs("-5") end)
P("bridge missing method", function() return al:nosuch() end)
P("bridge operator", function() return al + 1 end)
P("bridge index nil of java", function() return al.x.y end)
-- exception object details
local r2 = pack(pcall(function() return al:get() end))
if r2.n >= 4 then
    local e = r2[4]
    emit("exception object type=" .. type(e) .. " tostring=" .. esc(tostring(e)))
    emit("exception instanceof Exception=" .. tostring(pcall(instanceof, e, "Exception")) .. " " .. tostring(instanceof(e, "Exception")) .. " RuntimeException=" .. tostring(instanceof(e, "RuntimeException")))
    local ok, v = pcall(function() return e:getMessage() end)
    emit("exception getMessage => " .. tostring(ok) .. " " .. esc(tostring(v)))
    local ok2, v2 = pcall(function() return e:getClass() end)
    emit("exception getClass => " .. tostring(ok2) .. " " .. esc(tostring(v2)))
end
local r3 = pack(pcall(function() error("lua error") end))
emit("lua error third: " .. view(r3[3]) .. " fourth: " .. view(r3[4]))

-- drain: use up any poisoned argument entries (Q071) so the scenario's own calls are not affected
for _ = 1, 24 do
    pcall(function() return al:size() end)
    pcall(function() return al:get(0) end)
    pcall(function() return al:set(0, "a") end)
    pcall(function() return al:subList(0, 1) end)
    pcall(function() return al:add(0, "x") end)
end
