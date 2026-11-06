-- Lua-Java bridge probe 20 (run in debug mode): second pass of the signature crawl. For classes that have a class table
-- with `new` but gave no instance with no arguments, try constructor calls with small argument sets (counts 0 to 5 of
-- nil, numbers, text, booleans, an empty list, an empty map, an empty table) and list the declared signatures of the first
-- instance made. Written for this project. Output lines: TRY (before each class, so a native crash names it), HIT, MISS, SIG.
-- The class names come from the file candidates (a Lua list pasted in by the runner script).
local rawemit = emit
local function emit(line)
    for _ = 1, 8 do if pcall(rawemit, line) then return end end
end
local function drain()
    local streak = 0
    for _ = 1, 200 do
        local ok, v = pcall(function() return ArrayList.new():size() end)
        if ok and v == 0 then streak = streak + 1 else streak = 0 end
        if streak >= 4 then return end
    end
end
local function esc(s) return (tostring(s):gsub('[%c"\\]', function(c) return string.format("\\u%04x", string.byte(c)) end)) end
local function resolve(path)
    local v = _G
    for part in string.gmatch(path, "[^%.]+") do
        if type(v) ~= "table" then return nil end
        v = v[part]
    end
    return v
end
local ARGSETS = {
    { label = "()", n = 0, args = {} },
    { label = "(nil)", n = 1, args = { nil } },
    { label = "(0)", n = 1, args = { 0 } },
    { label = "('')", n = 1, args = { "" } },
    { label = "(true)", n = 1, args = { true } },
    { label = "(list)", n = 1, args = "list" },
    { label = "(map)", n = 1, args = "map" },
    { label = "({})", n = 1, args = "table" },
    { label = "(0,0)", n = 2, args = { 0, 0 } },
    { label = "('','')", n = 2, args = { "", "" } },
    { label = "(0,'')", n = 2, args = { 0, "" } },
    { label = "('',0)", n = 2, args = { "", 0 } },
    { label = "(nil,nil)", n = 2, args = { nil, nil } },
    { label = "(0,0,0)", n = 3, args = { 0, 0, 0 } },
    { label = "('','','')", n = 3, args = { "", "", "" } },
    { label = "(0,0,'')", n = 3, args = { 0, 0, "" } },
    { label = "(nil,nil,nil)", n = 3, args = { nil, nil, nil } },
    { label = "(0,0,0,0)", n = 4, args = { 0, 0, 0, 0 } },
    { label = "(0,0,0,0,0)", n = 5, args = { 0, 0, 0, 0, 0 } },
}
local function argsFor(set)
    if set.args == "list" then return 1, { ArrayList.new() } end
    if set.args == "map" then return 1, { HashMap.new() } end
    if set.args == "table" then return 1, { {} } end
    return set.n, set.args
end
local function methodsJson(inst)
    local rows = {}
    for i = 0, (getNumClassFunctions(inst) or 0) - 1 do
        local f = getClassFunction(inst, i)
        if f ~= nil then
            local n = getMethodParameterCount(f)
            local p = {}
            for j = 0, (n or 0) - 1 do p[#p + 1] = '"' .. esc(getMethodParameter(f, j)) .. '"' end
            rows[#rows + 1] = '{"sig":"' .. esc(f) .. '","n":' .. tostring(n) .. ',"p":[' .. table.concat(p, ",") .. "]}"
        end
    end
    return rows
end
local hits, misses = 0, 0
local CANDIDATES = { --CANDIDATES-- }
local classOfMeta = {}
for cls, mt in pairs(__classmetatables) do classOfMeta[mt] = tostring(cls) end
for _, path in ipairs(CANDIDATES) do
    emit("TRY " .. path)
    local tbl = resolve(path)
    local found
    if type(tbl) == "table" and type(rawget(tbl, "new")) == "function" then
        for _, set in ipairs(ARGSETS) do
            local n, a = argsFor(set)
            local ok, v = pcall(function() return tbl.new(unpack(a, 1, n)) end)
            if ok and type(v) == "userdata" and classOfMeta[getmetatable(v)] ~= nil then
                found = { set = set.label, inst = v }
                break
            end
            if not ok then drain() end
        end
    end
    if found then
        hits = hits + 1
        local okm, rows = pcall(methodsJson, found.inst)
        emit('HIT {"path":"' .. esc(path) .. '","class":"' .. esc(classOfMeta[getmetatable(found.inst)]) .. '","args":"' .. esc(found.set) .. '","n_methods":' .. tostring(okm and #rows or -1) .. ',"methods":[' .. (okm and table.concat(rows, ",") or "") .. "]}")
    else
        misses = misses + 1
        emit("MISS " .. path)
    end
end
emit("SUMMARY hits=" .. hits .. " misses=" .. misses)
