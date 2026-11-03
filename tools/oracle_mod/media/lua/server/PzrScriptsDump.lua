-- pzr scripts dump: one JSON line per script object of the kinds listed in KINDS below (evolved recipes, fixings,
-- timed actions, ...). Written for this project; nothing here is copied from the game. The generic encoder of
-- PzrRecipesDump.lua is used, so the value encodings and references are the same as in recipes_dump.
--
-- Line fields: scenario, kind (one of the KINDS names), sample (1..N per kind), name, order (position in the list the
-- game returns, 1-based), props (every zero-argument getter), extra (values read through calls that need an
-- argument, per kind), bodies (source id and text of each definition).
-- The first line is kind "meta": the count of every kind and the readable getter names per class.
PzrScriptsDump = {}

local function jsonString(s) return PzrItemsDump.jsonString(s) end

local function listOf(javaList)
    local out = {}
    if javaList ~= nil then
        for i = 0, javaList:size() - 1 do out[#out + 1] = javaList:get(i) end
    end
    return out
end

local function call(obj, name, ...)
    local args = { ... }
    local ok, v = pcall(function() return obj[name](obj, unpack(args)) end)
    if ok then return v end
    return nil
end

local function bodiesJson(obj)
    local ok, list = pcall(function() return obj:getLoadedScriptBodies() end)
    if not ok or list == nil then return "null" end
    local out = {}
    for i = 0, list:size() - 1 do out[#out + 1] = jsonString(tostring(list:get(i))) end
    return "[" .. table.concat(out, ",") .. "]"
end

local function stringsJson(strings)
    local out = {}
    for i, s in ipairs(strings) do out[i] = jsonString(s) end
    return "[" .. table.concat(out, ",") .. "]"
end

-- The names of the recipes the game offers for a fresh item of the given full type (RecipeManager.getEvolvedRecipe
-- with no character and no ingredient test), for the item as it is and for the item set to cooked.
local function offeredFor(full, cooked)
    local ok, item = pcall(function() return instanceItem(full) end)
    if not ok or not item then return "NOITEM" end
    if cooked then pcall(function() item:setCooked(true) end) end
    local okR, list = pcall(function() return RecipeManager.getEvolvedRecipe(item, nil, nil, false) end)
    if not okR or list == nil then return "ERR" end
    local names = {}
    for _, r in ipairs(listOf(list)) do names[#names + 1] = tostring(call(r, "getUntranslatedName")) end
    return table.concat(names, ";")
end

-- "base", "base_cooked", "result", "result_cooked": the recipes offered for the recipe's base and result items.
local function evolvedLookup(recipe)
    local base, result = call(recipe, "getBaseItem"), call(recipe, "getFullResultItem")
    local function pair(label, full)
        if full == nil then return jsonString(label) .. ":null," .. jsonString(label .. "_cooked") .. ":null" end
        return jsonString(label) .. ":" .. jsonString(offeredFor(full, false)) .. ","
            .. jsonString(label .. "_cooked") .. ":" .. jsonString(offeredFor(full, true))
    end
    return "{" .. pair("base", base) .. "," .. pair("result", result) .. "}"
end

-- Evolved recipes: for each item the recipe accepts (in the order of the recipe's own list), "<full type>|<use>|<c>"
-- with c = 1 when a fresh item of that type needs the recipe's cooked flag to be false (reads the flag through the
-- recipe's cooked test, because the flag itself has no getter), and the recipe's name as the game shows it.
local function evolvedExtra(recipe)
    local fresh = {}
    local out = {}
    for _, itemRecipe in ipairs(listOf(recipe:getPossibleItems())) do
        local full = tostring(call(itemRecipe, "getFullType"))
        local item = fresh[full]
        if item == nil then
            local ok, made = pcall(function() return instanceItem(full) end)
            item = ok and made or false
            fresh[full] = item
        end
        local verdict = "?"
        if item then
            local okTest, passes = pcall(function() return recipe:needToBeCooked(item) end)
            if okTest then verdict = passes and "0" or "1" end
        end
        out[#out + 1] = full .. "|" .. tostring(call(itemRecipe, "getUse")) .. "|" .. verdict
    end
    return '{"items":' .. stringsJson(out) .. ',"lookup":' .. evolvedLookup(recipe) .. "}"
end

-- Fixings: for each item a fixing requires (first the fixing's own list), the names of the fixings
-- FixingManager.getFixes returns for a fresh item of that type, in the order returned.
local function fixingExtra(fixing)
    local out = {}
    local required = call(fixing, "getRequiredItem")
    if required ~= nil then
        for _, full in ipairs(listOf(required)) do
            local ok, item = pcall(function() return instanceItem(full) end)
            if ok and item then
                local okFix, fixes = pcall(function() return FixingManager.getFixes(item) end)
                if okFix and fixes ~= nil then
                    local names = {}
                    for _, f in ipairs(listOf(fixes)) do names[#names + 1] = tostring(call(f, "getName")) end
                    out[#out + 1] = full .. "=" .. table.concat(names, ";")
                else
                    out[#out + 1] = full .. "=ERR"
                end
            else
                out[#out + 1] = full .. "=NOITEM"
            end
        end
    end
    return '{"fixes":' .. stringsJson(out) .. "}"
end

-- Models: one text per attachment, in the model's own order: "<id>|<bone>|<offset x y z>|<rotate x y z>|<scale>" with
-- the numbers written to seven decimals.
local function attachmentExtra(model)
    local out = {}
    local n = call(model, "getAttachmentCount") or 0
    for i = 0, n - 1 do
        local a = call(model, "getAttachment", i)
        if a ~= nil then
            local off, rot = a:getOffset(), a:getRotate()
            out[#out + 1] = string.format("%s|%s|%.7f %.7f %.7f|%.7f %.7f %.7f|%.7f", tostring(a:getId()),
                tostring(a:getBone()), off:x(), off:y(), off:z(), rot:x(), rot:y(), rot:z(), a:getScale())
        end
    end
    return '{"attachments":' .. stringsJson(out) .. "}"
end

-- Sounds: what the sound table holds under the script's name (GameSounds.getSound is only called for known names,
-- because it creates a missing sound), and the distinct clips seen in many draws of a random clip, as
-- "<event>|<file>|<volume>|<pitch>|<min distance or ->|<max distance or ->|<stop immediate>" sorted.
local CLIP_DRAWS = 400
local function soundExtra(script)
    local name = script:getScriptObjectName()
    if not GameSounds.isKnownSound(name) then return '{"known":"b:false"}' end
    local sound = GameSounds.getSound(name)
    local seen, list = {}, {}
    for _ = 1, CLIP_DRAWS do
        local c = sound:getRandomClip()
        local text = string.format("%s|%s|%.7f|%.7f|%s|%s|%s", tostring(c:getEvent()), tostring(c:getFile()), c:getVolume(),
            c:getPitch(), c:hasMinDistance() and string.format("%.7f", c:getMinDistance()) or "-",
            c:hasMaxDistance() and string.format("%.7f", c:getMaxDistance()) or "-", tostring(c:isStopImmediate()))
        if not seen[text] then seen[text] = true; list[#list + 1] = text end
    end
    table.sort(list)
    return '{"known":"b:true","clips":' .. stringsJson(list) .. ',"gameSound":' .. PzrRecipesDump.encodeProps(sound, 1) .. "}"
end

-- Sound categories: the sounds of the category in the order of the game's sound table.
local function categoryExtra(category)
    local names = {}
    for _, sound in ipairs(listOf(GameSounds.getSoundsInCategory(category))) do names[#names + 1] = tostring(sound:getName()) end
    return '{"sounds":' .. stringsJson(names) .. "}"
end

-- Vehicles and vehicle templates. A vehicle script is read through the counts and indexed getters of the script
-- (areas, wheels, passengers, models, attachments, physics shapes) and through a runtime vehicle object made from
-- the script without adding it to the world (parts, with item types, container values, tables and function names).
-- Numbers are written with seven decimals, vectors as "x y z".
local function f7(x) return string.format("%.7f", x) end
local function vec3x(v) return f7(v:x()) .. " " .. f7(v:y()) .. " " .. f7(v:z()) end
local function vec2(v) return f7(v:x()) .. " " .. f7(v:y()) end
local function orNil(v) if v == nil then return "nil" end return tostring(v) end

local function indexed(count, read)
    local out = {}
    for i = 0, count - 1 do
        local ok, text = pcall(read, i)
        out[#out + 1] = ok and text or ("ERR " .. tostring(text))
    end
    return out
end

local function modelText(m)
    return table.concat({ orNil(m:getId()), orNil(m:getFile()), f7(m:getScale()), vec3x(m:getOffset()),
        vec3x(m:getRotate()), orNil(m:getAttachmentNameParent()), orNil(m:getAttachmentNameSelf()) }, "|")
end

-- Names to ask for when reading tables, animations and Lua function keys of vehicle parts. The scenario runner writes
-- them to pzr_names.txt (lines "<table|anim|func> <name>", taken from the script texts: only the names, never the
-- values); without the file the names found in the loaded script bodies are used.
local nameCandidates
local function collectCandidates(sm)
    if nameCandidates then return nameCandidates end
    local found = { table = {}, anim = {}, func = {} }
    local r = getFileReader("pzr_names.txt", false)
    if r then
        local line = r:readLine()
        while line do
            local kind, name = string.match(line, "^(%w+) (.+)$")
            if kind and found[kind] then found[kind][name] = true end
            line = r:readLine()
        end
        r:close()
    end
    local function sorted(set)
        local out = {}
        for k in pairs(set) do out[#out + 1] = k end
        table.sort(out)
        return out
    end
    nameCandidates = { tables = sorted(found.table), anims = sorted(found.anim), funcs = sorted(found.func) }
    return nameCandidates
end

-- A Lua table written as sorted "key=value" entries, nested tables in braces. Numeric keys are written n:<number>.
local function tableText(t)
    local keys = {}
    for k in pairs(t) do keys[#keys + 1] = k end
    table.sort(keys, function(a, b)
        local ta, tb = type(a), type(b)
        if ta ~= tb then return ta < tb end
        return a < b
    end)
    local out = {}
    for _, k in ipairs(keys) do
        local v = t[k]
        local keyText = type(k) == "number" and ("n:" .. tostring(k)) or ("s:" .. tostring(k))
        local valueText = type(v) == "table" and ("{" .. tableText(v) .. "}") or (type(v) .. ":" .. tostring(v))
        out[#out + 1] = keyText .. "=" .. valueText
    end
    return table.concat(out, ";")
end

local function scriptPartText(sp)
    return table.concat({ orNil(sp:getId()), orNil(sp:getMechanicArea()), f7(sp:getDurability()),
        tostring(sp:isMechanicRequireKey()), tostring(sp:isRepairMechanic()), tostring(sp:getModelCount()) }, "|")
end

local function partJson(vehicle, i, names)
    local part = vehicle:getPartByIndex(i)
    local items = part:getItemType()
    local itemText = "nil"
    if items ~= nil then itemText = table.concat(listOf(items), ";") end
    local parent = part:getParent()
    local script = part:getScriptPart()
    local fields = {
        id = part:getId(), area = orNil(part:getArea()), category = orNil(part:getCategory()),
        mechanicArea = orNil(part:getMechanicArea()), itemType = itemText, specificItem = tostring(part:isSpecificItem()),
        parent = parent and parent:getId() or "nil", childCount = tostring(part:getChildCount()),
        setAllModelsVisible = tostring(part:isSetAllModelsVisible()), wheelIndex = tostring(part:getWheelIndex()),
        durability = f7(part:getDurability()), mechanicRequireKey = tostring(script:isMechanicRequireKey()),
        repairMechanic = tostring(script:isRepairMechanic()), trunk = tostring(part:isVehicleTrunk()),
        seat = tostring(part:isSeat()), door = tostring(part:getDoor() ~= nil),
    }
    local window = part:getWindow()
    fields.window = window and tostring(window:isOpenable()) or "nil"
    if part:isContainer() then
        fields.container = table.concat({ tostring(part:getContainerCapacity()), orNil(part:getContainerContentType()),
            tostring(part:getContainerSeatNumber()), orNil(part:getContainerOpenSound()), orNil(part:getContainerCloseSound()),
            orNil(part:getContainerPutSound()), orNil(part:getContainerTakeSound()) }, "|")
    end
    local models = indexed(script:getModelCount(), function(k) return modelText(script:getModel(k)) end)
    local tables, funcs, anims = {}, {}, {}
    for _, n in ipairs(names.tables) do
        local t = part:getTable(n)
        if t ~= nil then tables[#tables + 1] = n .. "={" .. tableText(t) .. "}" end
    end
    for _, n in ipairs(names.funcs) do
        local f = part:getLuaFunction(n)
        if f ~= nil then funcs[#funcs + 1] = n .. "=" .. f end
    end
    for _, n in ipairs(names.anims) do
        if part:getAnimById(n) ~= nil then anims[#anims + 1] = n end
    end
    local keys = {}
    for k in pairs(fields) do keys[#keys + 1] = k end
    table.sort(keys)
    local out = {}
    for _, k in ipairs(keys) do out[#out + 1] = jsonString(k) .. ":" .. jsonString(fields[k]) end
    out[#out + 1] = '"models":' .. stringsJson(models)
    out[#out + 1] = '"tables":' .. stringsJson(tables)
    out[#out + 1] = '"functions":' .. stringsJson(funcs)
    out[#out + 1] = '"anims":' .. stringsJson(anims)
    return "{" .. table.concat(out, ",") .. "}"
end

-- The values of the script itself, as a JSON object body (without braces).
local function scriptValues(v)
    local out = {}
    local function put(name, text) out[#out + 1] = jsonString(name) .. ":" .. text end
    local function putList(name, list) put(name, stringsJson(list)) end
    put("extents", jsonString(vec3x(v:getExtents())))
    put("centerOfMassOffset", jsonString(vec3x(v:getCenterOfMassOffset())))
    put("physicsChassisShape", jsonString(vec3x(v:getPhysicsChassisShape())))
    put("shadowExtents", jsonString(vec2(v:getShadowExtents())))
    put("shadowOffset", jsonString(vec2(v:getShadowOffset())))
    put("extentsOffset", jsonString(vec2(v:getExtentsOffset())))
    local model = v:getModel()
    put("modelOffset", jsonString(model and vec3x(v:getModelOffset()) or "nil"))
    putList("models", indexed(v:getModelCount(), function(i) return modelText(v:getModelByIndex(i)) end))
    putList("attachments", indexed(v:getAttachmentCount(), function(i)
        local a = v:getAttachment(i)
        local can = a:getCanAttach()
        return table.concat({ orNil(a:getId()), orNil(a:getBone()), vec3x(a:getOffset()), vec3x(a:getRotate()),
            f7(a:getScale()), can and table.concat(listOf(can), ";") or "nil", f7(a:getZOffset()),
            tostring(a:isUpdateConstraint()) }, "|")
    end))
    putList("areas", indexed(v:getAreaCount(), function(i)
        local a = v:getArea(i)
        return table.concat({ a:getId(), f7(a:getX()), f7(a:getY()), f7(a:getW()), f7(a:getH()) }, "|")
    end))
    putList("wheels", indexed(v:getWheelCount(), function(i)
        local w = v:getWheel(i)
        return w:getId() .. "|" .. vec3x(w:getOffset())
    end))
    putList("passengers", indexed(v:getPassengerCount(), function(i)
        local p = v:getPassenger(i)
        local positions = indexed(p:getPositionCount(), function(k)
            local pos = p:getPosition(k)
            return table.concat({ orNil(pos:getId()), vec3x(pos:getOffset()), vec3x(pos:getRotate()), orNil(pos:getArea()) }, ",")
        end)
        return p:getId() .. "|" .. table.concat(positions, ";")
    end))
    putList("physics", indexed(v:getPhysicsShapeCount(), function(i)
        local s = v:getPhysicsShape(i)
        return table.concat({ s:getTypeString(), vec3x(s:getOffset()), vec3x(s:getExtents()), vec3x(s:getRotate()),
            f7(s:getRadius()), orNil(s:getPhysicsShapeScript()) }, "|")
    end))
    local crawl = {}
    -- the list reaches Lua only as text: the shortest text that reads back as the same 32-bit number
    for number in string.gmatch(tostring(v:getCrawlOffsets()), "[-%d.eE+]+") do crawl[#crawl + 1] = number end
    putList("crawlOffsets", crawl)
    local steering = {}
    for _, speed in ipairs({ 0, 10, 20, 45, 90, 200 }) do steering[#steering + 1] = f7(v:getSteeringClamp(speed)) end
    putList("steeringClamp", steering)
    putList("flags", { "notKillCrops=" .. tostring(v:notKillCrops()), "neverSpawnKey=" .. tostring(v:neverSpawnKey()),
        "useChassisPhysicsCollision=" .. tostring(v:useChassisPhysicsCollision()) })
    putList("zombieType", v:getZombieType() and listOf(v:getZombieType()) or { "nil" })
    putList("specialKeyRing", v:getSpecialKeyRing() and listOf(v:getSpecialKeyRing()) or { "nil" })
    putList("partsScript", indexed(v:getPartCount(), function(i) return scriptPartText(v:getPart(i)) end))
    return out
end

local function vehicleExtra(v)
    local names = collectCandidates(getScriptManager())
    local out = scriptValues(v)
    local runtime = BaseVehicle.new(getCell())
    runtime:setScriptName(v:getFullName())
    runtime:setScript()
    local parts = {}
    for i = 0, runtime:getPartCount() - 1 do parts[#parts + 1] = partJson(runtime, i, names) end
    out[#out + 1] = '"parts":[' .. table.concat(parts, ",") .. "]"
    local skins = {}
    for i = 0, v:getSkinCount() - 1 do
        runtime:setSkinIndex(i)
        skins[#skins + 1] = orNil(runtime:getSkin())
    end
    out[#out + 1] = '"skins":' .. stringsJson(skins)
    out[#out + 1] = '"runtimeScript":' .. jsonString(orNil(runtime:getScriptName()))
    return "{" .. table.concat(out, ",") .. "}"
end

local function templateExtra(t)
    local script = t:getScript()
    local out = scriptValues(script)
    out[#out + 1] = '"script":' .. PzrRecipesDump.encodeProps(script, 0)
    return "{" .. table.concat(out, ",") .. "}"
end

-- Trait and profession definitions: the experience boosts as sorted "<perk>=<level>" texts (the map's own text order
-- changes between runs) and the granted recipes in their own order.
local function boostsExtra(definition)
    local texts = {}
    local map = tostring(definition:getXpBoosts())
    for perk, level in string.gmatch(string.sub(map, 2, -2), "([^=,%s]+)=(-?%d+)") do texts[#texts + 1] = perk .. "=" .. level end
    table.sort(texts)
    return '{"xpBoosts":' .. stringsJson(texts) .. "}"
end

-- Sound timelines: the position of every key name that appears in the scripts (names file lines "timeline <key>").
local function timelineExtra(script)
    local positions = {}
    local r = getFileReader("pzr_names.txt", false)
    if r then
        local line = r:readLine()
        while line do
            local key = string.match(line, "^timeline (.+)$")
            if key then
                local at = script:getPosition(key)
                if at ~= -1 then positions[#positions + 1] = key .. "=" .. tostring(at) end
            end
            line = r:readLine()
        end
        r:close()
    end
    table.sort(positions)
    return '{"positions":' .. stringsJson(positions) .. "}"
end

-- Entity scripts: every component script of the entity in its own order, each with its zero-argument getters (the
-- generic encoder) and, where a getter needs an argument, the values read through it: the faces of a sprite config
-- (face id 0 to 5, layers, rows, tiles), the context menu entries, the bench channels. Component scripts of classes
-- the Lua bridge does not expose (resources, sprite overlay config, bench sounds) show only the base getters.
local FACE_IDS = { 0, 1, 2, 3, 4, 5 }

local function maskAddr(s) return (string.gsub(string.gsub(s, "@%x+", "@ADDR"), "0x%x+", "0xADDR")) end

local function componentTypeName(component)
    local name = string.gsub(tostring(component), "@.*$", "")
    name = string.gsub(name, "^.*%.", "")
    return (string.gsub(name, "Script$", ""))
end

local function tileText(tile)
    local name = call(tile, "getTileName")
    if name ~= nil then return tostring(name) end
    return (call(tile, "isBlocksSquare") and "-blocks" or "-free")
end

local function faceJson(face)
    local layers = {}
    for z = 0, (call(face, "getZLayers") or 0) - 1 do
        local layer = call(face, "getLayer", z)
        local rows = {}
        for y = 0, ((layer and call(layer, "getHeight")) or 0) - 1 do
            local row = call(layer, "getRow", y)
            local tiles = {}
            for x = 0, ((row and call(row, "getWidth")) or 0) - 1 do tiles[#tiles + 1] = tileText(call(row, "getTile", x)) end
            rows[#rows + 1] = table.concat(tiles, " ")
        end
        layers[#layers + 1] = stringsJson(rows)
    end
    return '{"name":' .. jsonString(tostring(call(face, "getFaceName"))) .. ',"width":' .. tostring(call(face, "getTotalWidth"))
        .. ',"height":' .. tostring(call(face, "getTotalHeight")) .. ',"zLayers":' .. tostring(call(face, "getZLayers"))
        .. ',"light":' .. jsonString(tostring(call(face, "getLightsourceOffsetX")) .. " " .. tostring(call(face, "getLightsourceOffsetY"))
            .. " " .. tostring(call(face, "getLightsourceOffsetZ"))) .. ',"layers":[' .. table.concat(layers, ",") .. "]}"
end

local function componentExtra(typeName, component)
    if typeName == "SpriteConfig" then
        local faces = {}
        for _, id in ipairs(FACE_IDS) do
            local face = call(component, "getFace", id)
            faces[#faces + 1] = face ~= nil and faceJson(face) or "null"
        end
        return '"faces":[' .. table.concat(faces, ",") .. "]"
    elseif typeName == "ContextMenuConfig" then
        local out = {}
        local entries = call(component, "getEntries")
        for _, e in ipairs(listOf(entries)) do
            out[#out + 1] = PzrRecipesDump.encodeProps(e, 1)
        end
        return '"entries":[' .. table.concat(out, ",") .. "]"
    elseif typeName == "CraftRecipeComponent" then
        local recipe = call(component, "getCraftRecipe")
        return '"translationName":' .. jsonString(tostring(recipe ~= nil and call(recipe, "getTranslationName") or "nil"))
    elseif typeName == "CraftBench" then
        local f, e = call(component, "getFluidInputChannels"), call(component, "getEnergyInputChannels")
        return '"fluidChannels":' .. jsonString(maskAddr(tostring(f))) .. ',"energyChannels":' .. jsonString(maskAddr(tostring(e)))
    end
    return nil
end

local function entityExtra(entity)
    local comps = {}
    for _, c in ipairs(listOf(call(entity, "getComponentScripts"))) do
        local typeName = componentTypeName(c)
        local ok, props = pcall(PzrRecipesDump.encodeProps, c, 0)
        if not ok then props = '{"part_error":' .. jsonString(tostring(props)) .. "}" end
        local okX, extra = pcall(componentExtra, typeName, c)
        local text = '{"type":' .. jsonString(typeName) .. ',"props":' .. props
        if okX and extra then text = text .. "," .. extra elseif not okX then text = text .. ',"part_error":' .. jsonString(tostring(extra)) end
        comps[#comps + 1] = text .. "}"
    end
    return '{"components":[' .. table.concat(comps, ",") .. "]}"
end

-- UI skins: the skin the game built (XuiManager.GetSkin) is asked for every entity style alias, every colour name and
-- every (Lua class, style alias) pair that appears in the texts of the skin scripts; the names come from the texts, the
-- values from the game. A name the skin does not know reads as nil.
local COMPONENT_TYPES = { "Attributes", "FluidContainer", "SpriteConfig", "Lua", "Parts", "Signals", "Script", "UiConfig",
    "CraftLogic", "FurnaceLogic", "TestComponent", "MashingLogic", "DryingLogic", "MetaTag", "Resources", "CraftBench",
    "CraftRecipe", "Durability", "DryingCraftLogic", "ContextMenuConfig", "SpriteOverlayConfig", "CraftBenchSounds",
    "WallCoveringConfig", "Undefined" }

local function skinCandidates()
    local aliases, colors, styles = {}, {}, {}
    local skins = getScriptManager():getAllXuiSkinScripts()
    for _, script in ipairs(listOf(skins)) do
        for _, body in ipairs(listOf(call(script, "getLoadedScriptBodies"))) do
            local text = tostring(body)
            for a in string.gmatch(text, "[\n\r]%s*entity%s+([%w_%.%-]+)") do aliases[a] = true end
            for c in string.gmatch(text, "[\n\r]%s*(C_[%w_]+)%s*=") do colors[c] = true end
            for cls, alias in string.gmatch(text, "[\n\r]%s*([%w_]+)%s+([%w_%.]+)%s*[\n\r]?%s*{") do
                if cls ~= "entity" and cls ~= "xuiSkin" and cls ~= "module" then styles[cls .. " " .. alias] = true end
            end
            for cls in string.gmatch(text, "[\n\r]%s*([%w_]+)%s*[\n\r]?%s*{") do
                if cls ~= "entity" and cls ~= "colors" and cls ~= "imports" and cls ~= "components" and cls ~= "xuiSkin" and cls ~= "module" then
                    styles[cls] = true
                end
            end
        end
    end
    -- the entity styles that entity scripts name
    for _, e in ipairs(listOf(getScriptManager():getAllGameEntities())) do
        local ui = call(e, "getComponentScriptFor", ComponentType.UiConfig)
        if ui ~= nil then
            local alias = call(ui, "getEntityStyle")
            if alias ~= nil then aliases[tostring(alias)] = true end
        end
    end
    local function sorted(set) local t = {} for k in pairs(set) do t[#t + 1] = k end table.sort(t) return t end
    return sorted(aliases), sorted(colors), sorted(styles)
end

local function colorText(c)
    if c == nil then return "nil" end
    return string.format("%.4f %.4f %.4f %.4f", c:getRedFloat(), c:getGreenFloat(), c:getBlueFloat(), c:getAlphaFloat())
end

local function entityStyleJson(style)
    local comps = {}
    for _, ct in ipairs(COMPONENT_TYPES) do
        local okC, cs = pcall(function() return style:getComponentUiStyle(ComponentType[ct]) end)
        if okC and cs ~= nil then
            comps[#comps + 1] = jsonString(ct) .. ":{" .. '"panel":' .. jsonString(tostring(call(cs, "getLuaPanelClass")))
                .. ',"style":' .. jsonString(tostring(call(cs, "getXuiStyle"))) .. ',"enabled":' .. tostring(call(cs, "isEnabled"))
                .. ',"order":' .. tostring(call(cs, "getListOrderZ")) .. ',"displayName":' .. jsonString(tostring(call(cs, "getDisplayName")))
                .. ',"icon":' .. jsonString(tostring(call(cs, "getIcon") ~= nil)) .. "}"
        end
    end
    return '{"window":' .. jsonString(tostring(call(style, "getLuaWindowClass"))) .. ',"style":' .. jsonString(tostring(call(style, "getXuiStyle")))
        .. ',"displayName":' .. jsonString(tostring(call(style, "getDisplayName"))) .. ',"description":' .. jsonString(tostring(call(style, "getDescription")))
        .. ',"buildDescription":' .. jsonString(tostring(call(style, "getBuildDescription")))
        .. ',"canOpen":' .. jsonString(tostring(call(style, "getLuaCanOpenWindow") ~= nil)) .. ',"open":' .. jsonString(tostring(call(style, "getLuaOpenWindow") ~= nil))
        .. ',"icon":' .. jsonString(tostring(call(style, "getIcon") ~= nil)) .. ',"components":{' .. table.concat(comps, ",") .. "}}"
end

local function styleVarsJson(style)
    local vars = {}
    for _, v in ipairs(listOf(call(style, "getVars"))) do
        vars[#vars + 1] = jsonString(tostring(call(v, "getLuaTableKey"))) .. ":" .. jsonString(tostring(call(v, "getType")) .. "|"
            .. tostring(call(v, "isValueSet")) .. "|" .. tostring(call(v, "getValueString")))
    end
    return "{" .. table.concat(vars, ",") .. "}"
end

local function skinExtra(skinScript)
    local name = call(skinScript, "getScriptObjectName")
    local skin = XuiManager.GetSkin(name)
    if skin == nil or tostring(call(skin, "getName")) ~= tostring(name) then return '{"noSkin":true}' end
    local aliases, colors, styles = skinCandidates()
    local es = {}
    local okD, default = pcall(function() return skin:getEntityUiStyle(nil) end)
    if okD and default ~= nil then es[#es + 1] = '"":' .. entityStyleJson(default) end
    for _, a in ipairs(aliases) do
        local style = call(skin, "getEntityUiStyle", a)
        if style ~= nil then es[#es + 1] = jsonString(a) .. ":" .. entityStyleJson(style) end
    end
    local cs = {}
    for _, c in ipairs(colors) do cs[#cs + 1] = jsonString(c) .. ":" .. jsonString(colorText(call(skin, "color", c))) end
    local ss = {}
    for _, key in ipairs(styles) do
        local cls, alias = string.match(key, "^(%S+) ?(.*)$")
        local style
        if alias == "" then style = call(skin, "getDefault", cls) else style = call(skin, "get", cls, alias) end
        if style ~= nil then ss[#ss + 1] = jsonString(key) .. ":" .. styleVarsJson(style) end
    end
    -- the default style of every class that has named styles
    return '{"entityStyles":{' .. table.concat(es, ",") .. '},"colors":{' .. table.concat(cs, ",") .. '},"styles":{' .. table.concat(ss, ",") .. "}}"
end

-- Kinds with no stock block (registered for mods): the string list values, the items an item filter lets through
-- (asked about a fixed set of items), the filter a fluid filter script builds, legacy recipes and unique recipes.
local FILTER_PROBE_ITEMS = { "Base.Axe", "Base.Hammer", "Base.Nails", "Base.Log", "Base.Apple", "Base.Pistol", "Base.Bandage",
    "Base.WaterBottle", "Base.Plank" }

local function stringListExtra(list)
    return '{"values":' .. stringsJson((function()
        local out = {}
        for _, v in ipairs(listOf(call(list, "getValues"))) do out[#out + 1] = tostring(v) end
        return out
    end)()) .. "}"
end

local function itemFilterExtra(filter)
    local out = {}
    local sm = getScriptManager()
    for _, full in ipairs(FILTER_PROBE_ITEMS) do
        local item = sm:getItem(full)
        local allowed = item ~= nil and call(filter, "allowsItem", item) or nil
        out[#out + 1] = full .. "=" .. tostring(allowed)
    end
    return '{"allows":' .. stringsJson(out) .. "}"
end

local function fluidFilterExtra(script)
    local filter = call(script, "getFilter")
    local ok, props = pcall(PzrRecipesDump.encodeProps, filter, 0)
    return '{"filter":' .. (ok and props or "null") .. ',"single":' .. tostring(call(script, "isSingleFluid")) .. "}"
end

-- Scripts the game lists only by name lookup (ragdolls, physics hit reactions): the names come from the names file
-- (lines "<kind> <name>", read from the script texts); a name the game does not know gives no line.
local function namedScripts(kind, lookup)
    return function()
        local out = {}
        local r = getFileReader("pzr_names.txt", false)
        if r then
            local line = r:readLine()
            while line do
                local name = string.match(line, "^" .. kind .. " (.+)$")
                if name then
                    local ok, script = pcall(lookup, name)
                    if ok and script ~= nil then out[#out + 1] = script end
                end
                line = r:readLine()
            end
            r:close()
        end
        return out
    end
end

local KINDS = {
    { kind = "evolved_recipe",
      list = function(sm) return listOf(sm:getAllEvolvedRecipesList()) end,
      name = function(o) return o:getUntranslatedName() end,
      extra = evolvedExtra },
    { kind = "fixing",
      list = function(sm) return listOf(sm:getAllFixing(ArrayList.new())) end,
      name = function(o) return o:getName() end,
      extra = fixingExtra },
    { kind = "model",
      list = function(sm) return listOf(sm:getAllModelScripts()) end,
      name = function(o) return o:getScriptObjectName() end,
      extra = attachmentExtra },
    { kind = "sound",
      list = function(sm) return listOf(sm:getAllGameSounds()) end,
      name = function(o) return o:getScriptObjectName() end,
      extra = soundExtra },
    { kind = "sound_category",
      list = function() return listOf(GameSounds.getCategories()) end,
      name = function(o) return o end,
      extra = categoryExtra,
      plain = true },
    { kind = "vehicle",
      list = function(sm) return listOf(sm:getAllVehicleScripts()) end,
      name = function(o) return o:getScriptObjectName() end,
      extra = vehicleExtra },
    { kind = "vehicle_template",
      list = function(sm) return listOf(sm:getAllVehicleTemplates()) end,
      name = function(o) return o:getScriptObjectName() end,
      extra = templateExtra },
    { kind = "mannequin",
      list = function(sm) return listOf(sm:getAllMannequinScripts()) end,
      name = function(o) return o:getScriptObjectName() end },
    { kind = "sound_timeline",
      list = function(sm) return listOf(sm:getAllSoundTimelines()) end,
      name = function(o) return o:getScriptObjectName() end,
      extra = timelineExtra },
    { kind = "animation_mesh",
      list = function(sm) return listOf(sm:getAllAnimationsMeshes()) end,
      name = function(o) return o:getScriptObjectName() end },
    { kind = "physics_shape",
      list = function(sm) return listOf(sm:getAllPhysicsShapes()) end,
      name = function(o) return o:getScriptObjectName() end },
    { kind = "clock",
      list = function(sm) return listOf(sm:getAllClockScripts()) end,
      name = function(o) return o:getScriptObjectName() end },
    { kind = "engine_rpm",
      list = function(sm) return listOf(sm:getAllVehicleEngineRPMs()) end,
      name = function(o) return o:getScriptObjectName() end },
    { kind = "runtime_animation",
      list = function(sm) return listOf(sm:getAllRuntimeAnimationScripts()) end,
      name = function(o) return o:getScriptObjectName() end },
    { kind = "ragdoll",
      list = function(sm) return namedScripts("ragdoll", function(n) return sm:getRagdollScript(n) end)() end,
      name = function(o) return o:getScriptObjectName() end },
    { kind = "physics_hit_reaction",
      list = function(sm) return namedScripts("hitreaction", function(n) return sm:getPhysicsHitReactionScript(n) end)() end,
      name = function(o) return o:getScriptObjectName() end },
    { kind = "trait",
      list = function() return listOf(CharacterTraitDefinition.getTraits()) end,
      name = function(o) return tostring(o:getType()) end,
      extra = boostsExtra },
    { kind = "profession",
      list = function() return listOf(CharacterProfessionDefinition.getProfessions()) end,
      name = function(o) return tostring(o:getType()) end,
      extra = boostsExtra },
    { kind = "entity",
      list = function(sm) return listOf(sm:getAllGameEntities()) end,
      name = function(o) return o:getScriptObjectName() end,
      extra = entityExtra },
    { kind = "xui_skin",
      list = function(sm) return listOf(sm:getAllXuiSkinScripts()) end,
      name = function(o) return o:getScriptObjectName() end,
      extra = skinExtra },
    { kind = "string_list", experimentOnly = true,
      list = function(sm) return listOf(sm:getAllStringLists()) end,
      name = function(o) return o:getScriptObjectName() end,
      extra = stringListExtra },
    { kind = "item_filter", experimentOnly = true,
      list = function(sm) return listOf(sm:getAllItemFilters()) end,
      name = function(o) return o:getScriptObjectName() end,
      extra = itemFilterExtra },
    { kind = "fluid_filter", experimentOnly = true,
      list = function(sm) return listOf(sm:getAllFluidFilters()) end,
      name = function(o) return o:getScriptObjectName() end,
      extra = fluidFilterExtra },
    { kind = "legacy_recipe", experimentOnly = true,
      list = function(sm) return listOf(sm:getAllRecipes()) end,
      name = function(o) return o:getScriptObjectName() end },
    { kind = "unique_recipe", experimentOnly = true,
      list = function(sm) return listOf(sm:getAllUniqueRecipes()) end,
      name = function(o) return o:getScriptObjectName() end },
    { kind = "timed_action",
      list = function(sm) return listOf(sm:getAllTimedActionScripts()) end,
      name = function(o) return o:getScriptObjectName() end },
}

local function linesOf(scenario, spec, objects)
    local entries = {}
    for i, obj in ipairs(objects) do
        entries[#entries + 1] = { obj = obj, name = tostring(spec.name(obj)), order = i }
    end
    table.sort(entries, function(a, b) return a.name < b.name end)
    local out = {}
    for i, e in ipairs(entries) do
        local ok, props
        if spec.plain then
            ok, props = true, '{"getName":' .. jsonString("s:" .. e.name) .. "}"
        else
            ok, props = pcall(PzrRecipesDump.encodeProps, e.obj, 0)
        end
        if not ok then props = '{"part_error":' .. jsonString(tostring(props)) .. "}" end
        local extra = "null"
        if spec.extra then
            local okE, text = pcall(spec.extra, e.obj)
            extra = okE and text or ('{"part_error":' .. jsonString(tostring(text)) .. "}")
        end
        out[#out + 1] = '{"scenario":' .. jsonString(scenario) .. ',"kind":"' .. spec.kind .. '","sample":' .. i
            .. ',"name":' .. jsonString(e.name) .. ',"order":' .. e.order .. ',"props":' .. props
            .. ',"extra":' .. extra .. ',"bodies":' .. (spec.plain and "[]" or bodiesJson(e.obj)) .. "}"
    end
    return out
end

-- Writes the meta line and every kind's lines; returns the counts as a JSON object text for the end line.
function PzrScriptsDump.run(write, scenario)
    local sm = getScriptManager()
    local all, counts = {}, {}
    for _, spec in ipairs(KINDS) do
        -- kinds with no stock block are only for experiments (PzrScriptsDump.marked): a golden line of them would be empty
        if not spec.experimentOnly then
            local okL, objects = pcall(spec.list, sm)
            if not okL then objects = {} end
            counts[#counts + 1] = jsonString(spec.kind) .. ":" .. #objects
            for _, l in ipairs(linesOf(scenario, spec, objects)) do all[#all + 1] = l end
        end
    end
    local countsText = "{" .. table.concat(counts, ",") .. "}"
    write('{"scenario":' .. jsonString(scenario) .. ',"kind":"meta","counts":' .. countsText
        .. ',"classes":' .. PzrRecipesDump.classesJson() .. "}")
    for _, l in ipairs(all) do write(l) end
    return countsText
end

-- Development aid for spec writers (scenario "explore"): the lines of one kind whose name starts with one of marks.
function PzrScriptsDump.marked(kindName, marks, emit)
    local sm = getScriptManager()
    for _, spec in ipairs(KINDS) do
        if spec.kind == kindName then
            for _, l in ipairs(linesOf("explore", spec, spec.list(sm))) do
                for _, m in ipairs(marks) do
                    if string.find(l, '"name":"' .. m, 1, true) then emit(l) break end
                end
            end
        end
    end
end

function PzrScriptsDump.kindNames()
    local out = {}
    for _, spec in ipairs(KINDS) do out[#out + 1] = spec.kind end
    return out
end
