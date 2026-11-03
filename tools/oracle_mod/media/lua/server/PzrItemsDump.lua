-- pzr items dump: writes one JSON line per item the script manager knows, with every value that the item object
-- exposes through a zero-argument getter. Written for this project; nothing here is copied from the game.
--
-- Discovery is generic. Every exposed object has a metatable whose __index table lists its public method names.
-- A name is a getter candidate when it starts with get, is, can, has or ignore. A candidate is "readable" when it
-- can be called with no arguments (the call is tried once on a sample object; methods that need arguments raise
-- an error and are listed in the meta line instead). Only these names are called; no setter or loader is.
--
-- Value encoding (every value is a JSON string, array or object; nil values are left out):
--   "b:true" / "b:false"     boolean
--   "n:<text>"               number; <text> is the engine's own text for the double (exact round trip)
--   "s:<text>"               string
--   "o:<text>"               opaque object, its text form with hexadecimal addresses replaced by ADDR
--   [ ... ]                  ordered list
--   {"set":[ ... ]}          unordered collection, elements sorted by their encoded text
--   {"class":C,"props":{}}   object with readable getters of its own (one nesting level), C = its class name
--
-- Line fields: scenario, kind ("meta" once, then "item"), sample, full (full type), props (script object getters),
-- script (the raw script lines of the item, newest definition first), bodies (source id and text of each loaded
-- definition, oldest first), inst (optional, see run).
PzrItemsDump = {}

local json_escape = function(c)
    return string.format("\\u%04x", string.byte(c))
end

local function jsonString(s)
    return '"' .. string.gsub(s, '[%c"\\\127-\255]', json_escape) .. '"'
end
PzrItemsDump.jsonString = jsonString

-- Names never called even though they look like getters: they return the object itself, its owner or module (no
-- stable text), or the raw script text, which the dump carries in its own fields.
local SKIP = {
    getClass = true, getModule = true, getParent = true,
    getLoadedScriptBodies = true, getScriptLines = true, getAllScriptLines = true, getBodyScriptLines = true,
    -- identity hash (differs per run) and a lookup that answers false when called without its argument
    hashCode = true, hasTag = true,
    -- machine-specific absolute path (the relative file name is dumped)
    getFileAbsPath = true,
    -- drawn at random between a minimum and maximum each time the scripts load (measured: differs between boots)
    getInitialAmount = true,
}
local MAX_DEPTH = 1

local prefixes = { "^get", "^is", "^can", "^has", "^ignore" }
local function isCandidate(name)
    if SKIP[name] then return false end
    for _, p in ipairs(prefixes) do
        if string.find(name, p) then return true end
    end
    return false
end

local function metaOf(obj)
    local ok, mt = pcall(getmetatable, obj)
    if ok and type(mt) == "table" and type(mt.__index) == "table" then return mt end
    return nil
end

-- Sorted candidate names and their functions for the class of obj.
local classCache = {}
local function classOf(obj)
    local mt = metaOf(obj)
    if not mt then return nil end
    local cached = classCache[mt]
    if cached then return cached end
    local names = {}
    for k, v in pairs(mt.__index) do
        if type(k) == "string" and type(v) == "function" and isCandidate(k) then names[#names + 1] = k end
    end
    table.sort(names)
    local entry = { names = names, fn = mt.__index, readable = nil }
    classCache[mt] = entry
    return entry
end

-- Keep only the names that can be called with no arguments on obj; remember the rest.
local function settleReadable(entry, obj)
    if entry.readable then return end
    local readable, needsArgs = {}, {}
    for _, n in ipairs(entry.names) do
        if pcall(entry.fn[n], obj) then readable[#readable + 1] = n else needsArgs[#needsArgs + 1] = n end
    end
    entry.readable, entry.needsArgs = readable, needsArgs
end

local function className(obj)
    local ok, c = pcall(function() return obj:getClass() end)
    if ok and c ~= nil then return (string.gsub(tostring(c), "^class ", "")) end
    return nil
end

local function maskAddresses(s)
    s = string.gsub(s, "@%x%x%x%x%x%x+", "@ADDR")
    s = string.gsub(s, "0x%x%x%x%x%x%x+", "0xADDR")
    return s
end

local function toArray(obj)
    local ok, t = pcall(function() return obj:toArray() end)
    if ok and type(t) == "table" then return t end
    return nil
end

local encode

-- Properties of obj: a table from getter name to the encoded value, and the names in sorted order.
local function propMap(obj, depth)
    local entry = classOf(obj)
    local map, order = {}, {}
    if not entry then return map, order end
    settleReadable(entry, obj)
    for _, n in ipairs(entry.readable) do
        local r = { pcall(entry.fn[n], obj) }
        if r[1] and #r > 1 and r[2] ~= nil then
            local okEncode, e = pcall(encode, r[2], depth)
            if not okEncode then e = jsonString("e:" .. maskAddresses(tostring(e))) end
            if e then
                map[n] = e
                order[#order + 1] = n
            end
        end
    end
    return map, order
end

local function encodeProps(obj, depth)
    local map, order = propMap(obj, depth)
    local parts = {}
    for i, n in ipairs(order) do parts[i] = jsonString(n) .. ":" .. map[n] end
    return "{" .. table.concat(parts, ",") .. "}"
end

-- Development aid for spec writers (scenario "explore"): the encoded properties of one item.
function PzrItemsDump.propMap(item)
    return propMap(item, 0)
end

local function encodeCollection(arr, depth, sorted)
    local out = {}
    for i = 1, #arr do
        out[i] = encode(arr[i], depth) or '"z:"'
    end
    if sorted then
        table.sort(out)
        return '{"set":[' .. table.concat(out, ",") .. "]}"
    end
    return "[" .. table.concat(out, ",") .. "]"
end

local DEFAULT_TEXT = "^[%w_.$]+@%x+$"

encode = function(v, depth)
    local ty = type(v)
    if v == nil then return nil end
    if ty == "boolean" then return '"b:' .. tostring(v) .. '"' end
    if ty == "number" then return '"n:' .. tostring(v) .. '"' end
    if ty == "string" then return jsonString("s:" .. v) end
    if ty ~= "userdata" and ty ~= "table" then return jsonString("o:" .. ty) end
    local cname = className(v) or ""
    if string.find(cname, "List$") or string.find(cname, "Set$") or cname == "java.util.Vector" then
        local arr = toArray(v)
        if arr then return encodeCollection(arr, depth, string.find(cname, "Set$") ~= nil) end
    end
    local text = tostring(v)
    if depth < MAX_DEPTH and string.find(text, DEFAULT_TEXT) and classOf(v) then
        return '{"class":' .. jsonString(cname) .. ',"props":' .. encodeProps(v, depth + 1) .. "}"
    end
    return jsonString("o:" .. maskAddresses(text))
end

local function stringList(list)
    local out = {}
    if list ~= nil then
        for i = 0, list:size() - 1 do out[#out + 1] = jsonString(tostring(list:get(i))) end
    end
    return "[" .. table.concat(out, ",") .. "]"
end

-- The runtime object a script makes: {"class":C,"props":{...}} for instanceItem(fullType), or an error marker.
local function instanceJson(fullType)
    local ok, inv = pcall(function() return instanceItem(fullType) end)
    if not ok or inv == nil then
        return '{"error":' .. jsonString(maskAddresses(tostring(inv))) .. "}"
    end
    return '{"class":' .. jsonString(className(inv) or "") .. ',"props":' .. encodeProps(inv, 0) .. "}"
end

-- A part of an item line, or a marker naming the failure so that one bad part does not lose the item.
-- A part that fails is tried up to three times: measured, the first read of an item's script lines sometimes
-- raises an argument-count error that the next read of the same item does not.
local function part(name, fn, ...)
    local ok, text
    for _ = 1, 3 do
        ok, text = pcall(fn, ...)
        if ok then return text end
    end
    return '{"part_error":' .. jsonString(name .. ": " .. maskAddresses(tostring(text))) .. "}"
end

-- One JSON line for an item.
function PzrItemsDump.itemLine(scenario, sample, item, withInstances)
    local fn = classOf(item).fn
    local full = item:getFullName()
    -- The raw script text is read before any getter runs: measured, calling one of the getters on at least one
    -- item (the sound radius one on a battery charger) leaves the line list unreadable afterwards.
    local scriptText = part("script", function() return stringList(fn.getScriptLines(item)) end)
    local bodiesText = part("bodies", function() return stringList(fn.getLoadedScriptBodies(item)) end)
    return '{"scenario":' .. jsonString(scenario) .. ',"kind":"item","sample":' .. sample
        .. ',"full":' .. jsonString(full)
        .. ',"props":' .. part("props", encodeProps, item, 0)
        .. ',"script":' .. scriptText
        .. ',"bodies":' .. bodiesText
        .. (withInstances and (',"inst":' .. part("inst", instanceJson, full)) or "") .. "}"
end

-- One JSON line describing the discovery itself, for the validity checks and the implementer.
function PzrItemsDump.metaLine(scenario, item, count)
    local entry = classOf(item)
    settleReadable(entry, item)
    local function list(t)
        local o = {}
        for i, n in ipairs(t) do o[i] = jsonString(n) end
        return "[" .. table.concat(o, ",") .. "]"
    end
    return '{"scenario":' .. jsonString(scenario) .. ',"kind":"meta","items":' .. count
        .. ',"readable":' .. list(entry.readable) .. ',"needs_args":' .. list(entry.needsArgs) .. "}"
end

-- Writes the meta line, then one line per item sorted by full type. Returns the item count. With withInstances
-- every line also carries "inst": the readable values of the object instanceItem(fullType) makes. Those objects
-- draw random values (identifiers, colours, sizes), so that variant is not reproducible and is only for studies.
function PzrItemsDump.run(write, scenario, withInstances)
    local all = getScriptManager():getAllItems()
    local items = {}
    for i = 0, all:size() - 1 do items[#items + 1] = all:get(i) end
    table.sort(items, function(a, b) return a:getFullName() < b:getFullName() end)
    write(PzrItemsDump.metaLine(scenario, items[1], #items))
    for i = 1, #items do
        local item = items[i]
        local ok, line = pcall(PzrItemsDump.itemLine, scenario, i, item, withInstances)
        if not ok then
            line = '{"scenario":' .. jsonString(scenario) .. ',"kind":"error","sample":' .. i .. ',"full":'
                .. jsonString(item:getFullName()) .. ',"message":' .. jsonString(tostring(line)) .. "}"
        end
        write(line)
    end
    return #items
end
