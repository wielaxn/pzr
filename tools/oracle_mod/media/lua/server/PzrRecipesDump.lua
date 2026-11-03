-- pzr recipes dump: one JSON line per craft recipe the script manager holds (craftRecipe blocks and the recipes of
-- entity scripts), then one line per item with the item values that craft recipes fill in. Written for this
-- project; nothing here is copied from the game.
--
-- Discovery is generic, as in PzrItemsDump.lua: every exposed object lists its public methods in its metatable's
-- __index table; names starting with get, is, can, has or ignore that can be called with no arguments are read.
-- Objects are expanded two levels deep (recipe -> input or output line -> mapper), deeper objects are opaque.
-- References to other script objects are written by name so that a line never depends on object addresses:
--   "o:Item:<full type>", "o:CraftRecipe:<name>", "o:Fluid:<name>", "o:Energy:<name>", "o:ItemTag:<tag>",
--   "o:Perk:<id>", "o:Script:<full type>" (any other script object), "o:Texture" (textures; not comparable).
-- Value encodings are those of PzrItemsDump.lua (b:, n:, s:, o:, lists, {"set":[...]}, {"class","props"}).
--
-- Line fields: scenario, kind ("meta" once, "recipe", "item"), sample (1..N per kind), and
--   recipe: source ("craftRecipe" or "entity"), name, full (module and name), order (position in the manager's list, 1-based), props,
--           extra (values read through indexed accessors), bodies (source id and text of each definition)
--   item:   full, props (the craft-recipe-derived item values, read in name order)
PzrRecipesDump = {}

local jsonString = PzrItemsDump.jsonString

local SKIP = {
    getClass = true, getModule = true, getParent = true, hashCode = true,
    getLoadedScriptBodies = true, getScriptLines = true, getAllScriptLines = true, getBodyScriptLines = true,
    getFileAbsPath = true,
    -- back references (the line already belongs to its recipe) and lookups that need an argument
    getParentRecipe = true, hasTag = true,
    -- the same line objects as getInputs and getOutputs plus the '+' and '-' lines, which are reachable from the
    -- line they belong to; written as original line texts in "extra" instead
    getIoLines = true,
    -- single-implementation calls that need an index: called without it they raise an error that pcall does not catch
    -- (model scripts); read through the index in PzrScriptsDump.lua instead
    getAttachment = true, getVersion = true,
    -- a random draw: the sound dump enumerates the clips by many draws instead
    getRandomClip = true,
    -- vehicle scripts: lookups that need an index, an id or a speed (read through the counts in PzrScriptsDump.lua),
    -- random draws, and vectors (written with seven decimals in "extra"; the object's own text has four digits)
    getArea = true, getAreaById = true, getIndexOfAreaById = true, getIndexOfPartById = true,
    getIndexOfWheelById = true, getModelById = true, getModelByIndex = true, getPart = true, getPartById = true,
    getPassenger = true, getPassengerById = true, getPassengerIndex = true, getPhysicsShape = true, getSkin = true,
    getSteeringClamp = true, getWheel = true, getWheelById = true, hasZombieType = true, getRandomZombieType = true,
    getRandomSpecialKeyRing = true, getAnimById = true, getPositionById = true, getSwitchSeatById = true,
    getPosition = true, getAttachmentById = true,
    getExtents = true, getOffset = true, getRotate = true, getCenterOfMassOffset = true, getPhysicsChassisShape = true,
    getShadowExtents = true, getShadowOffset = true, getExtentsOffset = true, getModelOffset = true, getModel = true,
    getLightbar = true, getSounds = true, getTextures = true, getCrawlOffsets = true, getScript = true,
    -- trait and profession definitions: a hash map whose text order changes between runs (written sorted in "extra")
    getXpBoosts = true, getPosition = true, isGrantedRecipe = true, isMutuallyExclusive = true,
    -- entity scripts: the component scripts are written one by one in "extra"; sprite config faces need an index;
    -- skins: the lookups need names (read through the names found in the skin texts in PzrScriptsDump.lua)
    getComponentScripts = true, getFace = true, getEntityUiStyle = true, getComponentUiStyle = true, getEntityDisplayName = true,
    color = true, getDefault = true, get = true,
    -- entity fluid containers: a random draw between the initial percent bounds
    getInitialAmount = true,
}
local MAX_DEPTH = 2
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

-- The readable set of a class is settled on the first object of that class that is read.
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
    -- any length: identity hashes can be short (one run showed five hex digits)
    s = string.gsub(s, "@%x+", "@ADDR")
    s = string.gsub(s, "0x%x+", "0xADDR")
    return s
end

local function call(obj, name)
    local ok, v = pcall(function() return obj[name](obj) end)
    if ok then return v end
    return nil
end

-- A reference to another script object, or nil when v is not one.
local REF_BY_CLASS = {
    ["zombie.scripting.objects.Item"] = function(v) return "Item:" .. tostring(call(v, "getFullName")) end,
    ["zombie.scripting.entity.components.crafting.CraftRecipe"] = function(v) return "CraftRecipe:" .. tostring(call(v, "getName")) end,
    ["zombie.entity.components.fluids.Fluid"] = function(v) return "Fluid:" .. tostring(v) end,
    ["zombie.entity.energy.Energy"] = function(v) return "Energy:" .. tostring(v) end,
    ["zombie.scripting.objects.ItemTag"] = function(v) return "ItemTag:" .. tostring(v) end,
    ["zombie.characters.skills.PerkFactory$Perk"] = function(v) return "Perk:" .. tostring(v) end,
    ["zombie.core.textures.Texture"] = function(_) return "Texture" end,
}

local function referenceOf(v, cname)
    local f = REF_BY_CLASS[cname]
    if f then return f(v) end
    local full = call(v, "getScriptObjectFullType")
    if type(full) == "string" then return "Script:" .. full end
    return nil
end

local function toArray(obj)
    local ok, t = pcall(function() return obj:toArray() end)
    if ok and type(t) == "table" then return t end
    return nil
end

local encode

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
    local ref = referenceOf(v, cname)
    if ref then return jsonString("o:" .. ref) end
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

-- "<perk>:<level>" for each element an indexed accessor returns, from index 0 to count - 1.
local function indexedSkills(recipe, countName, getName, valueName)
    local n = call(recipe, countName) or 0
    local out = {}
    for i = 0, n - 1 do
        -- tried up to three times: measured, the very first indexed read of a run can fail in the Lua bridge
        -- (golden runs gave no value for the first recipe with an xpAward) while every later read succeeds
        local ok, s
        for _ = 1, 3 do
            ok, s = pcall(function() return recipe[getName](recipe, i) end)
            if ok and s ~= nil then break end
        end
        if ok and s ~= nil then
            out[#out + 1] = jsonString(tostring(call(s, "getPerk")) .. ":" .. tostring(call(s, valueName)))
        else
            out[#out + 1] = '"z:"'
        end
    end
    return "[" .. table.concat(out, ",") .. "]"
end

local function ioLinesJson(recipe)
    local out = {}
    local lines = call(recipe, "getIoLines")
    if lines ~= nil then
        for i = 0, lines:size() - 1 do
            local line = lines:get(i)
            local cname = className(line) or "?"
            local kind = string.find(cname, "Input", 1, true) and "input" or "output"
            out[#out + 1] = jsonString(kind .. ":" .. tostring(call(line, "getOriginalLine")))
        end
    end
    return "[" .. table.concat(out, ",") .. "]"
end

local function extraJson(recipe)
    local debugText = call(recipe, "generateDebugText")
    return '{"xpAward":' .. indexedSkills(recipe, "getXPAwardCount", "getXPAward", "getAmount")
        .. ',"skillRequired":' .. indexedSkills(recipe, "getRequiredSkillCount", "getRequiredSkill", "getLevel")
        .. ',"autoLearnAny":' .. indexedSkills(recipe, "getAutoLearnAnySkillCount", "getAutoLearnAnySkill", "getLevel")
        .. ',"autoLearnAll":' .. indexedSkills(recipe, "getAutoLearnAllSkillCount", "getAutoLearnAllSkill", "getLevel")
        .. ',"debugText":' .. jsonString(tostring(debugText))
        .. ',"ioLines":' .. ioLinesJson(recipe) .. "}"
end

local function part(name, fn, ...)
    local ok, text
    for _ = 1, 3 do
        ok, text = pcall(fn, ...)
        if ok then return text end
    end
    return '{"part_error":' .. jsonString(name .. ": " .. maskAddresses(tostring(text))) .. "}"
end

local function recipeLine(scenario, sample, entry)
    local recipe = entry.recipe
    local fn = classOf(recipe).fn
    local bodies = part("bodies", function() return stringList(fn.getLoadedScriptBodies(recipe)) end)
    return '{"scenario":' .. jsonString(scenario) .. ',"kind":"recipe","sample":' .. sample
        .. ',"source":' .. jsonString(entry.source) .. ',"name":' .. jsonString(entry.name)
        .. ',"full":' .. jsonString(entry.full)
        .. ',"order":' .. entry.order
        .. ',"props":' .. part("props", encodeProps, recipe, 0)
        .. ',"extra":' .. part("extra", extraJson, recipe)
        .. ',"bodies":' .. bodies .. "}"
end

-- The item values that craft recipes fill in, read in this order for every item (the order matters: the first
-- read of the researchable list and of the product flag also takes in the values of linked items).
local ITEM_PROPS = { "getResearchableRecipes", "getUsedInRecipes", "hasResearchableRecipes",
                     "isCraftRecipeProduct", "isUsedInBuildRecipes", "isUsedInRecipes" }

local function itemLine(scenario, sample, item)
    local parts = {}
    for _, n in ipairs(ITEM_PROPS) do
        local ok, v = pcall(function() return item[n](item) end)
        if ok and v ~= nil then
            parts[#parts + 1] = jsonString(n) .. ":" .. (encode(v, MAX_DEPTH) or '"z:"')
        elseif not ok then
            parts[#parts + 1] = jsonString(n) .. ":" .. jsonString("e:" .. maskAddresses(tostring(v)))
        end
    end
    return '{"scenario":' .. jsonString(scenario) .. ',"kind":"item","sample":' .. sample
        .. ',"full":' .. jsonString(item:getFullName()) .. ',"props":{' .. table.concat(parts, ",") .. "}}"
end

local function listOf(javaList)
    local out = {}
    if javaList ~= nil then
        for i = 0, javaList:size() - 1 do out[#out + 1] = javaList:get(i) end
    end
    return out
end

local function namesJson(t)
    local o = {}
    for i, n in ipairs(t or {}) do o[i] = jsonString(n) end
    return "[" .. table.concat(o, ",") .. "]"
end

-- Readable getter names per class seen, for the meta line (written after the recipes are read).
local function classesJson()
    local rows = {}
    for _, entry in pairs(classCache) do
        if entry.readable then rows[#rows + 1] = entry end
    end
    local out = {}
    for _, entry in ipairs(rows) do
        out[#out + 1] = '{"readable":' .. namesJson(entry.readable) .. ',"needs_args":' .. namesJson(entry.needsArgs) .. "}"
    end
    table.sort(out)
    return "[" .. table.concat(out, ",") .. "]"
end

function PzrRecipesDump.run(write, scenario)
    local sm = getScriptManager()
    local entries = {}
    for i, r in ipairs(listOf(sm:getAllCraftRecipes())) do
        entries[#entries + 1] = { recipe = r, source = "craftRecipe", name = r:getName(),
                                  full = r:getScriptObjectFullType(), order = i }
    end
    for i, r in ipairs(listOf(sm:getAllBuildableRecipes())) do
        entries[#entries + 1] = { recipe = r, source = "entity", name = r:getName(),
                                  full = r:getScriptObjectFullType(), order = i }
    end
    table.sort(entries, function(a, b)
        if a.full ~= b.full then return a.full < b.full end
        if a.source ~= b.source then return a.source < b.source end
        return a.order < b.order
    end)
    local lines = {}
    for i, entry in ipairs(entries) do
        local ok, line = pcall(recipeLine, scenario, i, entry)
        if not ok then
            line = '{"scenario":' .. jsonString(scenario) .. ',"kind":"error","sample":' .. i .. ',"name":'
                .. jsonString(entry.name) .. ',"message":' .. jsonString(tostring(line)) .. "}"
        end
        lines[#lines + 1] = line
    end
    local items = listOf(sm:getAllItems())
    table.sort(items, function(a, b) return a:getFullName() < b:getFullName() end)
    write('{"scenario":' .. jsonString(scenario) .. ',"kind":"meta","recipes":' .. #entries .. ',"items":' .. #items
        .. ',"item_props":' .. namesJson(ITEM_PROPS) .. ',"classes":' .. classesJson() .. "}")
    for _, line in ipairs(lines) do write(line) end
    for i, item in ipairs(items) do
        local ok, line = pcall(itemLine, scenario, i, item)
        if not ok then
            line = '{"scenario":' .. jsonString(scenario) .. ',"kind":"error","sample":' .. i .. ',"full":'
                .. jsonString(item:getFullName()) .. ',"message":' .. jsonString(tostring(line)) .. "}"
        end
        write(line)
    end
    return #entries, #items
end

-- Development aid for spec writers (scenario "explore"): one recipe line and one item line.
PzrRecipesDump.recipeLine = recipeLine
PzrRecipesDump.itemLine = itemLine

-- The generic encoder, for other dumps (PzrFluidsDump.lua): the readable values of obj as a JSON object text, and
-- one encoded value (references by name, objects expanded while depth < 2).
function PzrRecipesDump.encodeProps(obj, depth)
    return encodeProps(obj, depth or 0)
end

function PzrRecipesDump.encode(value, depth)
    return encode(value, depth or 0)
end

function PzrRecipesDump.classesJson()
    return classesJson()
end
