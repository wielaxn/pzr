-- pzr API surface dump (scenarios api_dump, api_signatures, lua_globals). Written for this project.
--
-- api_dump (plain server): what Lua can see of the engine. One line per exposed class (the keys of the global
-- __classmetatables with their method-name tables), per class table (the global tables that carry a `class` key and
-- the nested ones reached through them, with their static members and the kind of each), per global function and per
-- event name, then an end line with the counts.
-- api_signatures (server started with -Ddebug=true, which enables the reflection helpers): for every class an
-- instance of which can be obtained, the public methods and fields the reflection helpers list, with parameter counts.
-- lua_globals (plain server): every global name with its Lua type and size, the globals the oracle mod itself defines
-- left out (their names start with Pzr), and the lookup of the Lua function names that data scripts name.
--
-- Nothing here changes the game: only reads, plus zero-argument getter calls on sample objects in api_signatures.
PzrApiDump = {}

-- (This file loads before PzrItemsDump.lua, so it carries its own copy of the text encoder.)
local function jsonEscape(c) return string.format("\\u%04x", string.byte(c)) end
local function jsonString(s) return '"' .. string.gsub(s, '[%c"\\\127-\255]', jsonEscape) .. '"' end
local MOD_PREFIX = "Pzr"

local function q(s) return jsonString(tostring(s)) end

local function jsonList(list)
    local parts = {}
    for i, v in ipairs(list) do parts[i] = q(v) end
    return "[" .. table.concat(parts, ",") .. "]"
end

local function sortedKeys(t)
    local keys = {}
    for k, _ in pairs(t) do keys[#keys + 1] = tostring(k) end
    table.sort(keys)
    return keys
end

local function className(cls)
    return (string.gsub(tostring(cls), "^class ", ""))
end

local function isClassTable(v)
    return type(v) == "table" and rawget(v, "class") ~= nil
end

-- What kind of value a static member is, as Lua sees it. Integer-looking and decimal-looking userdata are the static
-- constants of numeric types other than double (spec lua-java-bridge V12).
local function memberKind(v)
    local t = type(v)
    if t ~= "userdata" then
        if t == "table" and isClassTable(v) then return "classtable" end
        return t
    end
    local s = tostring(v)
    if string.find(s, "^%-?%d+$") then return "userdata-int" end
    if string.find(s, "^%-?[%d%.]+[eE]?[%-%+]?%d*$") then return "userdata-decimal" end
    return "userdata"
end

local function memberList(tbl)
    local names = sortedKeys(tbl)
    local out = {}
    for _, name in ipairs(names) do
        out[#out + 1] = name .. ":" .. memberKind(tbl[name])
    end
    return out
end

local function tableSize(t)
    local n = 0
    for _ in pairs(t) do n = n + 1 end
    return n
end

-- Class lines ---------------------------------------------------------------------------------------------------

local function globalNamesByClass()
    local byClass = {}
    for name, v in pairs(_G) do
        if isClassTable(v) then
            local c = className(rawget(v, "class"))
            byClass[c] = byClass[c] or {}
            table.insert(byClass[c], tostring(name))
        end
    end
    for _, names in pairs(byClass) do table.sort(names) end
    return byClass
end

local function classLines(write, id)
    local byClass = globalNamesByClass()
    local rows = {}
    for cls, mt in pairs(__classmetatables) do
        rows[#rows + 1] = { name = className(cls), mt = mt }
    end
    table.sort(rows, function(a, b) return a.name < b.name end)
    local totalMethods = 0
    for _, row in ipairs(rows) do
        local idx = rawget(row.mt, "__index")
        local methods = {}
        if type(idx) == "table" then methods = sortedKeys(idx) end
        local metaKeys = sortedKeys(row.mt)
        totalMethods = totalMethods + #methods
        write('{"scenario":"' .. id .. '","kind":"class","class":' .. q(row.name) .. ',"index_type":' .. q(type(idx))
            .. ',"meta_keys":' .. jsonList(metaKeys) .. ',"globals":' .. jsonList(byClass[row.name] or {})
            .. ',"n_methods":' .. #methods .. ',"methods":' .. jsonList(methods) .. "}")
    end
    return #rows, totalMethods
end

-- Class tables: the global ones and the nested ones reached through them.
local function emitClassTable(write, id, path, tbl)
    local members = memberList(tbl)
    write('{"scenario":"' .. id .. '","kind":"classtable","path":' .. q(path) .. ',"class":' .. q(className(rawget(tbl, "class")))
        .. ',"n_members":' .. #members .. ',"members":' .. jsonList(members) .. "}")
end

local function classTableLines(write, id)
    local roots = {}
    for name, v in pairs(_G) do
        if isClassTable(v) then roots[#roots + 1] = { name = tostring(name), tbl = v } end
    end
    table.sort(roots, function(a, b) return a.name < b.name end)
    local top, nested = 0, 0
    for _, root in ipairs(roots) do
        emitClassTable(write, id, root.name, root.tbl)
        top = top + 1
        for _, member in ipairs(sortedKeys(root.tbl)) do
            local v = root.tbl[member]
            if isClassTable(v) then
                emitClassTable(write, id, root.name .. "." .. member, v)
                nested = nested + 1
            end
        end
    end
    return top, nested
end

-- What implements a global function, found by offering it where a number is expected: the error names the kind of the
-- offered value (spec lua-java-bridge E1). LuaJavaInvoker: one Java signature; MultiLuaJavaInvoker: overloaded Java
-- method; LuaClosure: defined by Lua code; others: functions of the Lua standard library of the game's VM.
local ORIGINS = { LuaJavaInvoker = "java", MultiLuaJavaInvoker = "java-overloaded", LuaClosure = "lua" }
local function functionOrigin(probeList, f)
    local _, message = pcall(probeList.get, probeList, f)
    local kind = string.match(tostring(message), "got (%S+)") or "unknown"
    return ORIGINS[kind] or ("library:" .. kind)
end

local function globalFunctionLines(write, id)
    local names = {}
    for name, v in pairs(_G) do
        if type(v) == "function" and string.sub(tostring(name), 1, #MOD_PREFIX) ~= MOD_PREFIX then names[#names + 1] = tostring(name) end
    end
    table.sort(names)
    local probeList = ArrayList.new()
    local byOrigin = {}
    for _, name in ipairs(names) do
        local origin = functionOrigin(probeList, _G[name])
        byOrigin[origin] = (byOrigin[origin] or 0) + 1
        write('{"scenario":"' .. id .. '","kind":"global_function","name":' .. q(name) .. ',"origin":' .. q(origin) .. "}")
    end
    local parts = {}
    for _, origin in ipairs(sortedKeys(byOrigin)) do parts[#parts + 1] = '"' .. origin .. '":' .. byOrigin[origin] end
    return #names, "{" .. table.concat(parts, ",") .. "}"
end

local function eventLines(write, id)
    local names = sortedKeys(Events)
    for _, name in ipairs(names) do
        write('{"scenario":"' .. id .. '","kind":"event","name":' .. q(name) .. "}")
    end
    return #names
end

function PzrApiDump.runSurface(write, id)
    local classes, methods = classLines(write, id)
    local top, nested = classTableLines(write, id)
    local gfuncs, origins = globalFunctionLines(write, id)
    local events = eventLines(write, id)
    return '"classes":' .. classes .. ',"method_entries":' .. methods .. ',"class_tables":' .. top
        .. ',"nested_class_tables":' .. nested .. ',"global_functions":' .. gfuncs .. ',"function_origins":' .. origins .. ',"events":' .. events
end

-- Reflection (debug mode) -------------------------------------------------------------------------------------

local MAX_CRAWL_CALLS = 60000      -- zero-argument getter calls over all sample objects
local MAX_LIST_ELEMENTS = 3        -- elements of a returned list looked at per list
local SAFE_GETTER = "^get[A-Z]"
-- getters that do not return stable sample objects or are known to be slow
local SKIP_GETTER = { getClass = true }
-- getters that need graphics resources the dedicated server does not have (calling them aborts the process natively)
local SKIP_PATTERNS = { "Texture", "Image", "Random", "Sound", "Audio", "Emitter", "Music", "Free", "Find", "Nearest", "Closest", "Best", "Search", "Spawn", "Outdoor", "Safe", "Valid", "Path", "Next" }
local function skipGetter(name)
    if SKIP_GETTER[name] then return true end
    for _, pattern in ipairs(SKIP_PATTERNS) do
        if string.find(name, pattern, 1, true) then return true end
    end
    return false
end

local function classOfValue(v, classOfMeta)
    if type(v) ~= "userdata" then return nil end
    local mt = getmetatable(v)
    if mt == nil then return nil end
    return classOfMeta[mt]
end

-- A call that failed as "no implementation" leaves a bookkeeping debt that makes the next valid calls fail with the
-- earlier message (spec lua-java-bridge E8). Pay it with cheap valid calls before the next probing call.
local function drainBookkeeping()
    local streak = 0
    for _ = 1, 3000 do
        local ok = pcall(getTimestampMs)
        local ok2, v = pcall(function() return ArrayList.new():size() end)
        if ok and ok2 and v == 0 then streak = streak + 1 else streak = 0 end
        if streak >= 8 then return end
    end
end

-- A line written before each risky step: if the server dies in native code, the last progress line names the step.
local function progress(st, step, name)
    pcall(st.write, '{"scenario":"' .. st.id .. '","kind":"progress","step":' .. q(step) .. ',"name":' .. q(name) .. "}")
end

-- The step about to run, in a file that is overwritten each time (debugging aid for native crashes).
local function trace(text)
    local w = getFileWriter("pzr_trace.txt", true, false)
    if w then w:write(text); w:close() end
end

local function newReflectionState(write, id)
    local classOfMeta = {}
    for cls, mt in pairs(__classmetatables) do classOfMeta[mt] = className(cls) end
    return { classOfMeta = classOfMeta, found = {}, order = {}, calls = 0, write = write, id = id }
end

local function remember(st, v, via)
    local c = classOfValue(v, st.classOfMeta)
    if c and not st.found[c] then
        st.found[c] = { inst = v, via = via, crawled = false }
        st.order[#st.order + 1] = c
    end
    return c
end

-- Methods of an instance as the reflection helpers list them.
local function reflectedMethods(inst)
    local n = getNumClassFunctions(inst)
    local out = {}
    for i = 0, (n or 0) - 1 do
        local f = getClassFunction(inst, i)
        if f ~= nil then out[#out + 1] = f end
    end
    return out
end

local function methodName(text)
    local head = string.match(text, "^(.-)%(")
    if not head then return nil end
    return string.match(head, "([^%.%s]+)$")
end

local function methodParams(text)
    local inner = string.match(text, "%((.-)%)")
    if inner == nil or inner == "" then return {} end
    local params = {}
    for p in string.gmatch(inner, "[^,]+") do params[#params + 1] = p end
    return params
end

-- Look at the values a list holds so classes of elements (items, objects, zombies) are found too.
local function crawlElements(st, value, via)
    local okSize, size = pcall(function() return value:size() end)
    if not okSize or type(size) ~= "number" then return end
    for i = 0, math.min(size, MAX_LIST_ELEMENTS) - 1 do
        local ok, e = pcall(function() return value:get(i) end)
        if ok then remember(st, e, via .. "[" .. i .. "]") end
    end
end

-- Call the zero-argument getters of the sample object of one class and keep the new classes they return.
local function crawlClass(st, cls)
    local entry = st.found[cls]
    entry.crawled = true
    progress(st, "crawl", cls)
    local inst = entry.inst
    local ok, methods = pcall(reflectedMethods, inst)
    if not ok then return end
    local seen = {}
    for _, f in ipairs(methods) do
        local text = tostring(f)
        local name = methodName(text)
        local params = methodParams(text)
        if name and #params == 0 and not seen[name] and string.find(name, SAFE_GETTER) and not skipGetter(name)
            and string.find(text, " static ") == nil and st.calls < MAX_CRAWL_CALLS then
            seen[name] = true
            trace(cls .. ":" .. name)
            local fn = inst[name]
            if type(fn) == "function" then
                st.calls = st.calls + 1
                local okc, value = pcall(fn, inst)
                if okc and value ~= nil then
                    local via = cls .. ":" .. name
                    if remember(st, value, via) then crawlElements(st, value, via) end
                end
            end
        end
    end
end

local function seedConstants(st, rootName, tbl)
    for _, key in ipairs(sortedKeys(tbl)) do
        local v = tbl[key]
        if type(v) == "userdata" then remember(st, v, "constant:" .. rootName .. "." .. key) end
    end
    local values = rawget(tbl, "values")
    if type(values) == "function" then
        local ok, list = pcall(values)
        if ok and type(list) == "table" then
            for i = 1, #list do remember(st, list[i], "values:" .. rootName .. "[" .. i .. "]") end
        end
    end
end

local function seedClassTables(st)
    local roots = {}
    for name, v in pairs(_G) do
        if isClassTable(v) then roots[#roots + 1] = tostring(name) end
    end
    table.sort(roots)
    for _, name in ipairs(roots) do
        local tbl = _G[name]
        seedConstants(st, name, tbl)
        for _, member in ipairs(sortedKeys(tbl)) do
            if isClassTable(tbl[member]) then seedConstants(st, name .. "." .. member, tbl[member]) end
        end
    end
end

-- Zero-argument global getters: the entry points to the engine's singletons.
local function seedGlobalGetters(st)
    local names = {}
    for name, v in pairs(_G) do
        if type(v) == "function" and string.find(tostring(name), SAFE_GETTER) then names[#names + 1] = tostring(name) end
    end
    table.sort(names)
    for _, name in ipairs(names) do
        progress(st, "global_getter", name)
        local ok, value = pcall(_G[name])
        if ok and value ~= nil then
            if remember(st, value, "global:" .. name) then crawlElements(st, value, "global:" .. name) end
        elseif not ok then
            drainBookkeeping()
        end
    end
end

-- One instance of every item type the script manager knows, so that the item subclasses are all met.
local function seedItems(st)
    progress(st, "items", "all")
    local ok, all = pcall(function() return getScriptManager():getAllItems() end)
    if not ok or all == nil then return end
    for i = 0, all:size() - 1 do
        local okItem, item = pcall(function() return instanceItem(all:get(i):getFullName()) end)
        if okItem and item ~= nil then remember(st, item, "item:" .. tostring(all:get(i):getFullName())) end
    end
end

local function crawlAll(st)
    local i = 1
    while i <= #st.order do
        local cls = st.order[i]
        if not st.found[cls].crawled then crawlClass(st, cls) end
        i = i + 1
    end
end

local function seedConstructors(write, id, st)
    local roots = {}
    for name, v in pairs(_G) do
        if isClassTable(v) and type(rawget(v, "new")) == "function" then roots[#roots + 1] = tostring(name) end
    end
    table.sort(roots)
    local tried, made = 0, 0
    for _, name in ipairs(roots) do
        local cls = className(rawget(_G[name], "class"))
        if not st.found[cls] then
            tried = tried + 1
            progress(st, "new", name)
            local ok, value = pcall(_G[name].new)
            if ok and value ~= nil then
                if remember(st, value, "new:" .. name) then made = made + 1 end
            else
                drainBookkeeping()
            end
        end
    end
    return tried, made
end

local function signatureLine(id, cls, entry)
    local inst = entry.inst
    local methods = reflectedMethods(inst)
    local rows, reflectedNames = {}, {}
    for _, f in ipairs(methods) do
        local text = tostring(f)
        local name = methodName(text)
        local count = getMethodParameterCount(f)
        local names = {}
        for j = 0, (count or 0) - 1 do names[#names + 1] = tostring(getMethodParameter(f, j)) end
        rows[#rows + 1] = '{"sig":' .. q(text) .. ',"n":' .. tostring(count) .. ',"p":' .. jsonList(names) .. "}"
        if name then reflectedNames[name] = true end
    end
    table.sort(rows)
    local mt = getmetatable(inst)
    local idx = mt and rawget(mt, "__index")
    local exposedOnly, reflectedOnly = {}, {}
    if type(idx) == "table" then
        for name, _ in pairs(idx) do
            if not reflectedNames[name] then exposedOnly[#exposedOnly + 1] = tostring(name) end
        end
        for name, _ in pairs(reflectedNames) do
            if rawget(idx, name) == nil then reflectedOnly[#reflectedOnly + 1] = name end
        end
    end
    table.sort(exposedOnly)
    table.sort(reflectedOnly)
    local fields = {}
    for i = 0, (getNumClassFields(inst) or 0) - 1 do fields[#fields + 1] = tostring(getClassField(inst, i)) end
    table.sort(fields)
    return '{"scenario":"' .. id .. '","kind":"signatures","class":' .. q(cls)
        .. ',"n_methods":' .. #methods .. ',"n_fields":' .. #fields
        .. ',"exposed_not_reflected":' .. jsonList(exposedOnly) .. ',"reflected_not_exposed":' .. jsonList(reflectedOnly)
        .. ',"fields":' .. jsonList(fields) .. ',"methods":[' .. table.concat(rows, ",") .. "]}", #methods
end

function PzrApiDump.runSignatures(write, id)
    -- The classes registered at the start. The reflection helpers register three more as they hand out Method, Field
    -- and Class values, so the list is taken before the crawl and the late ones are reported separately.
    local classes = {}
    for cls, _ in pairs(__classmetatables) do classes[#classes + 1] = className(cls) end
    table.sort(classes)
    local st = newReflectionState(write, id)
    seedClassTables(st)
    seedGlobalGetters(st)
    seedItems(st)
    crawlAll(st)
    local phaseA = #st.order
    local tried, made = seedConstructors(write, id, st)
    crawlAll(st)
    local late = 0
    for _ in pairs(__classmetatables) do late = late + 1 end
    late = late - #classes
    local withInstance, without, totalSigs, failed = 0, {}, 0, 0
    for _, cls in ipairs(classes) do
        local entry = st.found[cls]
        if entry then
            local ok, line, n = pcall(signatureLine, id, cls, entry)
            if ok then
                write(line)
                write('{"scenario":"' .. id .. '","kind":"via","class":' .. q(cls) .. ',"via":' .. q(entry.via) .. "}")
                withInstance = withInstance + 1
                totalSigs = totalSigs + n
            else
                failed = failed + 1
                write('{"scenario":"' .. id .. '","kind":"signature_error","class":' .. q(cls) .. ',"message":' .. q(line) .. "}")
            end
        else
            without[#without + 1] = cls
        end
    end
    for _, cls in ipairs(without) do
        write('{"scenario":"' .. id .. '","kind":"no_instance","class":' .. q(cls) .. "}")
    end
    return '"classes":' .. #classes .. ',"with_instance":' .. withInstance .. ',"without_instance":' .. #without
        .. ',"signatures":' .. totalSigs .. ',"signature_errors":' .. failed .. ',"registered_during_run":' .. late .. ',"found_before_constructors":' .. phaseA
        .. ',"constructors_tried":' .. tried .. ',"constructors_made":' .. made .. ',"getter_calls":' .. st.calls
end

-- Lua globals ---------------------------------------------------------------------------------------------------

local function readNames()
    local r = getFileReader("pzr_callbacks.txt", false)
    local out = {}
    if not r then return out end
    local line = r:readLine()
    while line do
        local key, name = string.match(line, "^(%S+)%s+(%S+)$")
        if key then out[#out + 1] = { key = key, name = name } end
        line = r:readLine()
    end
    r:close()
    return out
end

-- Resolve "A.B.C" through the global table; returns the Lua type of what is found, or "nil".
local function resolveDotted(name)
    local v = _G
    for part in string.gmatch(name, "[^%.]+") do
        if type(v) ~= "table" then return "nil" end
        v = v[part]
        if v == nil then return "nil" end
    end
    return type(v)
end

function PzrApiDump.runGlobals(write, id)
    local values, odd = {}, {}
    for k, v in pairs(_G) do
        if type(k) == "string" then values[k] = v else odd[#odd + 1] = type(k) .. "->" .. type(v) end
    end
    table.sort(odd)
    local names = sortedKeys(values)
    local counts, own = {}, 0
    -- the oracle mod's own globals are left out of the listing and out of the size of _G
    local own_total = 0
    for _, name in ipairs(names) do
        if string.sub(name, 1, #MOD_PREFIX) == MOD_PREFIX then own_total = own_total + 1 end
    end
    for _, name in ipairs(names) do
        if string.sub(name, 1, #MOD_PREFIX) == MOD_PREFIX then
            own = own + 1
        else
            local v = values[name]
            local t = type(v)
            counts[t] = (counts[t] or 0) + 1
            local size = ""
            if t == "table" then size = tostring(tableSize(v)) end
            if name == "_G" then size = tostring(tableSize(v) - own_total) end
            local classTable = ""
            if isClassTable(v) then classTable = className(rawget(v, "class")) end
            write('{"scenario":"' .. id .. '","kind":"global","name":' .. q(name) .. ',"type":' .. q(t)
                .. ',"size":' .. q(size) .. ',"class":' .. q(classTable) .. "}")
        end
    end
    for _, o in ipairs(odd) do
        write('{"scenario":"' .. id .. '","kind":"nonstring_key","key_value_types":' .. q(o) .. "}")
    end
    local resolved, missing, total = 0, 0, 0
    local keysOf, order = {}, {}
    for _, e in ipairs(readNames()) do
        if not keysOf[e.name] then keysOf[e.name] = {}; order[#order + 1] = e.name end
        table.insert(keysOf[e.name], e.key)
    end
    table.sort(order)
    for _, name in ipairs(order) do
        local keys = keysOf[name]
        table.sort(keys)
        local t = resolveDotted(name)
        total = total + 1
        if t == "function" then resolved = resolved + 1 else missing = missing + 1 end
        write('{"scenario":"' .. id .. '","kind":"callback","name":' .. q(name) .. ',"fields":' .. jsonList(keys)
            .. ',"type":' .. q(t) .. "}")
    end
    local kinds = {}
    for _, k in ipairs(sortedKeys(counts)) do kinds[#kinds + 1] = '"' .. k .. '":' .. counts[k] end
    return '"globals":' .. (#names - own) .. ',"nonstring_keys":' .. #odd .. ',"mod_globals_left_out":' .. own .. ',"by_type":{' .. table.concat(kinds, ",")
        .. '},"callbacks":' .. total .. ',"callbacks_function":' .. resolved .. ',"callbacks_not_function":' .. missing
end

-- Values (scenario lua_values): what the constants of the class tables are, the shape of the engine-made tables, the order
-- of the events that fired before the dump, and the result of some calls that shipped Lua makes while it loads.
-- Lines: `constant` (path, member, kind, class, text), `shape` (path, members as name:kind), `event_fired` (position, name,
-- argument types), `probe` (code, results as type:text pairs).

local function constantLine(write, id, path, name, v)
    local kind = memberKind(v)
    if string.sub(kind, 1, 8) ~= "userdata" or name == "class" then return 0 end
    local okClass, cls = pcall(function() return v:getClass() end)
    local classText = okClass and cls ~= nil and className(cls) or ""
    -- A Java value with no text of its own prints `<class>@<address>`; the address changes from run to run.
    local text = string.gsub(string.gsub(tostring(v), "@%x+", "@ADDR"), "/0x%x+", "/0xADDR")
    if classText == "" then classText = string.match(text, "^([%w%.%$_]+)@ADDR") or "" end
    if #text > 160 then text = string.sub(text, 1, 160) end
    write('{"scenario":"' .. id .. '","kind":"constant","path":' .. q(path) .. ',"member":' .. q(name) .. ',"member_kind":'
        .. q(kind) .. ',"class":' .. q(classText) .. ',"text":' .. q(text) .. "}")
    return 1
end

local function constantLines(write, id)
    local roots = {}
    for name, v in pairs(_G) do
        if isClassTable(v) then roots[#roots + 1] = { name = tostring(name), tbl = v } end
    end
    table.sort(roots, function(a, b) return a.name < b.name end)
    local total = 0
    for _, root in ipairs(roots) do
        for _, member in ipairs(sortedKeys(root.tbl)) do
            local v = root.tbl[member]
            total = total + constantLine(write, id, root.name, member, v)
            if isClassTable(v) then
                for _, inner in ipairs(sortedKeys(v)) do
                    total = total + constantLine(write, id, root.name .. "." .. member, inner, v[inner])
                end
            end
        end
    end
    return total
end

-- Globals that are tables the engine or a map made, not shipped Lua: their members, two levels down (class tables stop it).
local SHAPE_ROOTS = { "java", "org", "se", "fmod", "zombie", "Hook", "CoopServer", "VoiceManager", "array", "forageData",
    "InfoPanelFlags", "SpriteGridCache", "objects", "regions", "forageZones" }
local SHAPE_DEPTH = 8

local function shapeTable(write, id, path, tbl, depth)
    local members = memberList(tbl)
    write('{"scenario":"' .. id .. '","kind":"shape","path":' .. q(path) .. ',"n_members":' .. #members
        .. ',"members":' .. jsonList(members) .. "}")
    if depth >= SHAPE_DEPTH then return end
    for _, name in ipairs(sortedKeys(tbl)) do
        local v = tbl[name]
        if type(v) == "table" and not isClassTable(v) then shapeTable(write, id, path .. "." .. name, v, depth + 1) end
    end
end

local function shapeLines(write, id)
    local n = 0
    for _, name in ipairs(SHAPE_ROOTS) do
        local v = rawget(_G, name)
        if type(v) == "table" then shapeTable(write, id, name, v, 1); n = n + 1 end
    end
    return n
end

-- Calls whose results shipped Lua depends on while it loads. Each is run in protected mode; a result is `type:text`.
local PROBES = {
    "return isServer(), isClient()",
    "return getDebug()",
    "return SGlobalObjects.getSystemCount()",
    "local a, b = getTileOverlays(), getTileOverlays() return type(a), rawequal(a, b)",
    "local a, b = getContainerOverlays(), getContainerOverlays() return type(a), rawequal(a, b)",
    "local a, b = getWorld(), getWorld() return type(a), rawequal(a, b)",
    "local a, b = getTextManager(), getTextManager() return type(a), rawequal(a, b)",
    "local a, b = BentFences.getInstance(), BentFences.getInstance() return type(a), rawequal(a, b)",
    "local a, b = BrokenFences.getInstance(), BrokenFences.getInstance() return type(a), rawequal(a, b)",
    "local a, b = MapSymbolDefinitions.getInstance(), MapSymbolDefinitions.getInstance() return type(a), rawequal(a, b)",
    "local a, b = BodyLocations.getGroup('Human'), BodyLocations.getGroup('Human') return type(a), rawequal(a, b)",
    "local a, b = BodyLocations.getGroup('PzrNoSuch'), BodyLocations.getGroup('PzrNoSuch') return type(a), rawequal(a, b)",
    "local a, b = AttachedLocations.getGroup('Human'), AttachedLocations.getGroup('Human') return type(a), rawequal(a, b)",
    "return KeyNamer.clear()",
    "local a = {1, 2, {x = 3}, y = 4} local b = copyTable(a) return type(b), rawequal(a, b), #b, rawequal(a[3], b[3]), b[3].x, b.y",
    "local a = {1, 2, {x = 3}, y = 4} local b = copyTable(a) b[3].x = 9 b.y = 5 return a[3].x, a.y",
    "local d = {z = 1} local r = copyTable(d, {y = 2, w = {v = 1}}) return rawequal(r, d), d.y, d.z, type(d.w)",
    "local d = {z = 1} local s = {y = 2, w = {v = 1}} copyTable(d, s) return rawequal(d.w, s.w)",
    "local r = copyTable(nil) return type(r), next(r) == nil",
    "local a = setmetatable({x = 1}, {__index = {q = 2}}) local b = copyTable(a) return b.x, b.q, getmetatable(b) ~= nil",
    "return tostring(Vector2.new(1, 2):getX())",
    "return type(ArrayList.new()), ArrayList.new():size()",
}

local function packed(...) return { n = select("#", ...), ... } end

local function resultText(results)
    local parts = {}
    for i = 2, results.n do
        local v = results[i]
        parts[#parts + 1] = type(v) .. ":" .. tostring(v)
    end
    return parts
end

local function probeLines(write, id)
    for i, code in ipairs(PROBES) do
        local fn, err = loadstring(code)
        local parts
        if not fn then parts = { "compile_error:" .. tostring(err) }
        else
            local results = packed(pcall(fn))
            if results[1] then parts = resultText(results)
            else parts = { "error:" .. tostring(results[2]) } end
        end
        write('{"scenario":"' .. id .. '","kind":"probe","n":' .. i .. ',"code":' .. q(code) .. ',"results":' .. jsonList(parts) .. "}")
    end
    return #PROBES
end

-- Event order: handlers added when this file loads (shipped Lua has loaded by then) see the events that fire later.
local fired = {}
local function listenToEvents()
    for name, ev in pairs(Events) do
        -- the weather events fire as often as the climate model decides, which differs from run to run
        if type(ev) == "table" and type(ev.Add) == "function" and string.sub(name, 1, 9) ~= "OnWeather" then
            pcall(ev.Add, function(...)
                local types = {}
                for i = 1, select("#", ...) do types[#types + 1] = type((select(i, ...))) end
                fired[#fired + 1] = { name = tostring(name), types = types }
            end)
        end
    end
end

-- Only the lua_values scenario listens: the other scenarios must see an unchanged game.
local function scenarioIsValues()
    local r = getFileReader("pzr_oracle_scenario.txt", false)
    if not r then return false end
    local line, found = r:readLine(), false
    while line do
        if string.match(line, "^%s*id%s*=%s*lua_values%s*$") then found = true end
        line = r:readLine()
    end
    r:close()
    return found
end
if scenarioIsValues() then listenToEvents() end

local function eventFiredLines(write, id)
    for i, e in ipairs(fired) do
        write('{"scenario":"' .. id .. '","kind":"event_fired","position":' .. i .. ',"name":' .. q(e.name)
            .. ',"arg_types":' .. jsonList(e.types) .. "}")
    end
    return #fired
end

function PzrApiDump.runValues(write, id)
    local constants = constantLines(write, id)
    local shapes = shapeLines(write, id)
    local probes = probeLines(write, id)
    local events = eventFiredLines(write, id)
    return '"constants":' .. constants .. ',"shape_roots":' .. shapes .. ',"probes":' .. probes .. ',"events_fired":' .. events
end
