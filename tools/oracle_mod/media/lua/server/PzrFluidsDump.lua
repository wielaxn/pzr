-- pzr fluids dump: one JSON line per fluid definition script and per fluid object the game made from it, and per
-- energy definition script. Written for this project; nothing here is copied from the game. The generic encoder
-- of PzrRecipesDump.lua is used, so the value encodings and references are the same as in recipes_dump.
--
-- Line fields: scenario, kind ("meta" once, then "fluid_script", "fluid", "energy_script"), sample (1..N per kind),
-- name, order (position in the list the game returns, 1-based), props, bodies (script lines only: source id and
-- text of each definition).
PzrFluidsDump = {}

-- Resolved when called: this file loads before PzrItemsDump.lua and PzrRecipesDump.lua (files load in name order).
local function jsonString(s) return PzrItemsDump.jsonString(s) end

local function listOf(javaList)
    local out = {}
    if javaList ~= nil then
        for i = 0, javaList:size() - 1 do out[#out + 1] = javaList:get(i) end
    end
    return out
end

local function bodiesJson(obj)
    local ok, list = pcall(function() return obj:getLoadedScriptBodies() end)
    if not ok or list == nil then return "null" end
    local out = {}
    for i = 0, list:size() - 1 do out[#out + 1] = jsonString(tostring(list:get(i))) end
    return "[" .. table.concat(out, ",") .. "]"
end

local function lines(scenario, kind, objects, nameOf)
    local entries = {}
    for i, obj in ipairs(objects) do
        entries[#entries + 1] = { obj = obj, name = tostring(nameOf(obj)), order = i }
    end
    table.sort(entries, function(a, b) return a.name < b.name end)
    local out = {}
    for i, e in ipairs(entries) do
        local ok, props = pcall(PzrRecipesDump.encodeProps, e.obj, 0)
        if not ok then props = '{"part_error":' .. jsonString(tostring(props)) .. "}" end
        out[#out + 1] = '{"scenario":' .. jsonString(scenario) .. ',"kind":"' .. kind .. '","sample":' .. i
            .. ',"name":' .. jsonString(e.name) .. ',"order":' .. e.order .. ',"props":' .. props
            .. (kind == "fluid" and "" or (',"bodies":' .. bodiesJson(e.obj))) .. "}"
    end
    return out
end

function PzrFluidsDump.run(write, scenario)
    local sm = getScriptManager()
    local scripts = listOf(sm:getAllFluidDefinitionScripts())
    local okF, fluids = pcall(function() return listOf(Fluid.getAllFluids()) end)
    if not okF then fluids = {} end
    local okE, energies = pcall(function() return listOf(sm:getAllEnergyDefinitionScripts()) end)
    if not okE then energies = {} end
    local all = {}
    for _, l in ipairs(lines(scenario, "fluid_script", scripts, function(s) return s:getScriptObjectName() end)) do all[#all + 1] = l end
    for _, l in ipairs(lines(scenario, "fluid", fluids, function(f) return tostring(f) end)) do all[#all + 1] = l end
    for _, l in ipairs(lines(scenario, "energy_script", energies, function(s) return s:getScriptObjectName() end)) do all[#all + 1] = l end
    write('{"scenario":' .. jsonString(scenario) .. ',"kind":"meta","fluid_scripts":' .. #scripts .. ',"fluids":' .. #fluids
        .. ',"energy_scripts":' .. #energies .. ',"fluid_list_ok":' .. tostring(okF) .. ',"energy_list_ok":' .. tostring(okE)
        .. ',"classes":' .. PzrRecipesDump.classesJson() .. "}")
    for _, l in ipairs(all) do write(l) end
    return #scripts, #fluids, #energies
end
