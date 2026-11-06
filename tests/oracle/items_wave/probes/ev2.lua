-- ev2: what the dish inherits from its base when the addition makes a new item (sim.crafting.evolved.state.001), and the minimum water.
local sm = getScriptManager()
local sqf = freeSquare(true)
local function newp() return IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), sqf:getX() + 0.5, sqf:getY() + 0.5, 0) end
local lines = ctx.read_lines("pzr_evolved_list.txt") or {}
local STATES = {
  fresh = function(b) end,
  cooked = function(b) b:setCooked(true) end,
  burnt = function(b) b:setBurnt(true) end,
  rotten = function(b) b:setAge(b:getOffAgeMax() + 1) end,
  stale = function(b) b:setAge(b:getOffAge() + 0.1) end,
  aged2 = function(b) b:setAge(2.5) end,
  frozen = function(b) pcall(function() b:setFrozen(true) end) end,
  cooked_rotten = function(b) b:setCooked(true); b:setAge(b:getOffAgeMax() + 1) end,
}
local order = {"fresh", "cooked", "burnt", "rotten", "stale", "aged2", "frozen", "cooked_rotten"}
local function st(it)
  local s = {t = it:getFullType()}
  for _, g in ipairs({"isCooked", "isBurnt", "isRotten", "isFrozen", "isFresh"}) do local ok, v = pcall(function() return it[g](it) end); if ok then s[g] = v end end
  for _, g in ipairs({"getAge", "getHungerChange", "getCalories", "getOffAge", "getOffAgeMax", "getCookingTime", "getHeat", "getFreezingTime"}) do local ok, v = pcall(function() return it[g](it) end); if ok and type(v) == "number" then s[g] = v end end
  return s
end
local done = 0
for _, line in ipairs(lines) do
  local rname, items = string.match(line, "^([^\t]+)\t(.*)$")
  local recipe = rname and sm:getEvolvedRecipe(rname)
  if recipe and done < 60 then
    local baseFull = tostring(recipe:getBaseItem())
    for it in string.gmatch(items, "[^,]+") do
      local entry = recipe:getItemsList():get(it)
      local usedFull = entry and entry:getFullType() or ("Base." .. it)
      -- first find out whether this pair makes a new item
      local p = newp()
      local base0, used0 = instanceItem(baseFull), instanceItem(usedFull)
      local ok0, ret0 = pcall(function() return recipe:addItem(base0, used0, p) end)
      if ok0 and ret0 ~= nil and ret0 ~= base0 then
        local row = {kind="ev2", recipe=rname, base=baseFull, ingredient=usedFull, result=ret0:getFullType(), states={}}
        for _, name in ipairs(order) do
          local base, used = instanceItem(baseFull), instanceItem(usedFull)
          pcall(function() STATES[name](base) end)
          local before = st(base)
          local ok, ret = pcall(function() return recipe:addItem(base, used, newp()) end)
          local entry2 = {before=before, ok=ok}
          if ok and ret ~= nil then entry2.after = st(ret); entry2.same = (ret == base) end
          row.states[name] = entry2
        end
        ctx.emit(row)
        done = done + 1
        break
      end
    end
  end
end
ctx.emit({kind="ev2_done", n=done})
