-- E19 probe. 1) the first indexed xpAward read of a stock recipe, before any other recipe read (twice);
-- 2) hash values of the six tags the E19 items carry; 3) recipe, item and energy lines of the experiment;
-- 4) samples of the initial fluid amount of a few containers (component reads and new item instances).
local emit = ...
local sm = getScriptManager()
local r = sm:getCraftRecipe("AddCraftedTriggerToBomb")
for attempt = 1, 3 do
    local ok, s = pcall(function() return r:getXPAward(0) end)
    local text = ok and s ~= nil and (tostring(s:getPerk()) .. ":" .. tostring(s:getAmount())) or ("fail " .. tostring(s))
    emit("X " .. attempt .. " " .. text)
end
local ok2, s2 = pcall(function() return r:getRequiredSkill(0) end)
emit("X required " .. tostring(ok2) .. " " .. tostring(ok2 and s2 and s2:getLevel()))
for i = 1, 6 do
    local it = sm:getItem("Base.ZzT" .. i)
    local arr = it:getTags():toArray()
    for j = 1, #arr do emit("T " .. tostring(arr[j]) .. " " .. tostring(arr[j]:hashCode())) end
end
PzrRecipesDump.run(function(line)
    if string.find(line, '"full":"Base.Zz', 1, true) then emit(line) end
end, "explore")
local all = sm:getAllItems()
for i = 0, all:size() - 1 do
    local it = all:get(i)
    if string.find(it:getFullName(), "^Base%.Zz") then emit("L " .. PzrItemsDump.itemLine("explore", i, it, false)) end
end
for _, e in ipairs({ "ZzEnergyNoColour", "ZzEnergyTwo", "ZzEnergyR" }) do
    local es = sm:getEnergyDefinitionScript(e)
    emit("E " .. e .. " " .. tostring(es and es:getColor()))
end
local function fluidComponent(item)
    local list = item:getComponentScripts()
    for i = 0, list:size() - 1 do
        local c = list:get(i)
        if pcall(function() return c:getInitialAmount() end) then return c end
    end
    return nil
end
local N = 4000
for _, full in ipairs({ "Base.ZzBoxMin", "Base.ZzBoxOne", "Base.ZzBoxNone", "Base.Cologne", "Base.WineOpen", "Base.Canteen" }) do
    local c = fluidComponent(sm:getItem(full))
    local vals = {}
    for k = 1, N do vals[k] = c:getInitialAmount() end
    emit("S " .. full .. " " .. table.concat(vals, ","))
    local inst = {}
    for k = 1, 300 do
        local ok, v = pcall(function() return instanceItem(full):getFluidContainer():getAmount() end)
        inst[k] = ok and tostring(v) or "err"
    end
    emit("I " .. full .. " " .. table.concat(inst, ","))
end
emit("done")
