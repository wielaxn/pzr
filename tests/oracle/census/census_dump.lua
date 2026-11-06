-- Constants census probe (spec/sim/tunable-constants.md, "Census"). Runs in the `explore` scenario of the stock dedicated server.
-- Walks every global table of the Lua state (not the Java objects), lists every numeric leaf with its path and value,
-- and writes one JSON text per call of `emit`: a `table` line per global table, then `leaves` lines (at most 400 leaves each).
-- Own code for this project; it reads values through the Lua API only.
local emit = ...

-- The big output goes to one file in the cache's Lua folder (kept open: appending line by line through the oracle mod rewrites the whole file each time).
local out = getFileWriter("pzr_census.txt", true, false)
local function put(text) out:write(text .. "\n") end

local LEAVES_PER_LINE = 400
local MAX_DEPTH = 14
local OWN_PREFIX = "Pzr"

local function esc(s)
    s = tostring(s)
    if not string.find(s, '[\\"%c]') then return '"' .. s .. '"' end
    s = string.gsub(s, "\\", "\\\\")
    s = string.gsub(s, '"', '\\"')
    s = string.gsub(s, "\n", "\\n")
    s = string.gsub(s, "\r", "\\r")
    s = string.gsub(s, "\t", "\\t")
    s = string.gsub(s, "[%z\1-\31]", "?")
    return '"' .. s .. '"'
end

-- Plain text of a number. Values beyond 1e300 or below 1e-300 are named, not formatted (the formatter of the game's Lua runs for
-- a long time on them, found on the Java Double class table).
local function numberText(v)
    if v ~= v then return "nan" end
    if v == math.huge then return "inf" end
    if v == -math.huge then return "-inf" end
    if v ~= 0 and (v > 1e300 or v < -1e300) then return (v > 0) and "huge" or "-huge" end
    if v ~= 0 and v < 1e-300 and v > -1e-300 then return (v > 0) and "tiny" or "-tiny" end
    if v == math.floor(v) and v > -1e15 and v < 1e15 then return string.format("%d", v) end
    return tostring(v)
end

local function keyText(k)
    local t = type(k)
    if t == "string" then return k end
    if t == "number" then return "[" .. numberText(k) .. "]" end
    return "[" .. t .. "]"
end

-- keys sorted: numbers first (ascending), then strings (ascending), then other kinds (in the order met, rare)
local function sortedKeys(t)
    local nums, strs, rest = {}, {}, {}
    for k in pairs(t) do
        local tk = type(k)
        if tk == "number" then nums[#nums + 1] = k
        elseif tk == "string" then strs[#strs + 1] = k
        else rest[#rest + 1] = k end
    end
    table.sort(nums)
    table.sort(strs)
    for _, k in ipairs(strs) do nums[#nums + 1] = k end
    for _, k in ipairs(rest) do nums[#nums + 1] = k end
    return nums
end

local visited = {}   -- table -> path where it was first met
local globalsSeen = {}

local MAX_TABLES_PER_GLOBAL = 200000

-- A table that stands for a Java class (it holds the key "class") is not walked into: its members are made on access.
local function isJavaClass(t)
    return rawget(t, "class") ~= nil
end

local function walk(t, path, depth, acc)
    visited[t] = path
    acc.tables = acc.tables + 1
    if depth > acc.depth then acc.depth = depth end
    for _, k in ipairs(sortedKeys(t)) do
        local v = t[k]
        local tv = type(v)
        local p = (path == "") and keyText(k) or (path .. (type(k) == "string" and "." or "") .. keyText(k))
        if tv == "number" then
            if acc.java then acc.java_numbers = acc.java_numbers + 1
            else acc.leaves[#acc.leaves + 1] = { p, numberText(v) } end
        elseif tv == "table" then
            if visited[v] then
                acc.aliases = acc.aliases + 1
            elseif isJavaClass(v) then
                acc.java_refs = acc.java_refs + 1
            elseif depth >= MAX_DEPTH or acc.tables >= MAX_TABLES_PER_GLOBAL then
                acc.cut = acc.cut + 1
            else
                walk(v, p, depth + 1, acc)
            end
        else
            acc.other[tv] = (acc.other[tv] or 0) + 1
        end
    end
end

local function otherText(other)
    local parts = {}
    for _, k in ipairs(sortedKeys(other)) do parts[#parts + 1] = esc(k) .. ":" .. other[k] end
    return "{" .. table.concat(parts, ",") .. "}"
end

local names = {}
for k, v in pairs(_G) do
    if type(k) == "string" and type(v) == "table" and string.sub(k, 1, #OWN_PREFIX) ~= OWN_PREFIX and k ~= "_G" then
        names[#names + 1] = k
    end
end
table.sort(names)

local t0 = getTimestampMs and getTimestampMs() or 0
local totalLeaves, withLeaves, javaClass = 0, 0, 0
for _, name in ipairs(names) do
    local v = _G[name]
    if visited[v] then
        put('{"kind":"table","name":' .. esc(name) .. ',"alias_of":' .. esc(visited[v]) .. '}')
    else
        emit('{"kind":"begin","name":' .. esc(name) .. '}')
        local acc = { leaves = {}, tables = 0, depth = 0, aliases = 0, cut = 0, java_refs = 0, java = false, java_numbers = 0, other = {} }
        local isJava = rawget(v, "class") ~= nil
        acc.java = isJava
        walk(v, name, 0, acc)
        local n = #acc.leaves
        totalLeaves = totalLeaves + n
        if n > 0 then withLeaves = withLeaves + 1 end
        if isJava then javaClass = javaClass + 1 end
        put('{"kind":"table","name":' .. esc(name) .. ',"java_class":' .. tostring(isJava) .. ',"leaves":' .. n
            .. ',"tables":' .. acc.tables .. ',"depth":' .. acc.depth .. ',"aliases":' .. acc.aliases .. ',"java_numbers":' .. acc.java_numbers .. ',"java_refs":' .. acc.java_refs .. ',"cut":' .. acc.cut
            .. ',"other":' .. otherText(acc.other) .. ',"ms":' .. ((getTimestampMs and getTimestampMs() or 0) - t0) .. '}')
        local part = 0
        local i = 1
        while i <= n do
            local items = {}
            for j = i, math.min(n, i + LEAVES_PER_LINE - 1) do
                items[#items + 1] = "[" .. esc(acc.leaves[j][1]) .. "," .. esc(acc.leaves[j][2]) .. "]"
            end
            part = part + 1
            put('{"kind":"leaves","name":' .. esc(name) .. ',"part":' .. part .. ',"items":[' .. table.concat(items, ",") .. ']}')
            i = i + LEAVES_PER_LINE
        end
    end
end
put('{"kind":"summary","global_tables":' .. #names .. ',"with_numeric_leaves":' .. withLeaves .. ',"numeric_leaves":' .. totalLeaves
    .. ',"java_class_tables":' .. javaClass .. '}')
out:close()
emit('{"kind":"done","tables":' .. #names .. '}')
