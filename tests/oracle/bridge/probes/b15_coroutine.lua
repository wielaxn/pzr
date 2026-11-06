-- Lua-Java bridge probe 15: errors inside coroutines. Written for this project.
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
-- coroutines
local co = coroutine.create(function() error("incoro") end)
local r = pack(coroutine.resume(co))
local parts = {}
for i = 1, r.n do parts[#parts + 1] = "[" .. i .. "]" .. view(r[i]) end
emit("coroutine.resume error => n=" .. r.n .. " " .. table.concat(parts, " "))
local co2 = coroutine.create(function() local t; return t.x end)
r = pack(coroutine.resume(co2))
parts = {}
for i = 1, r.n do parts[#parts + 1] = "[" .. i .. "]" .. view(r[i]) end
emit("coroutine.resume index nil => n=" .. r.n .. " " .. table.concat(parts, " "))
local co3 = coroutine.create(function() return al:get("1") end)
r = pack(coroutine.resume(co3))
parts = {}
for i = 1, r.n do parts[#parts + 1] = "[" .. i .. "]" .. view(r[i]) end
emit("coroutine.resume bridge arg => n=" .. r.n .. " " .. table.concat(parts, " "))
