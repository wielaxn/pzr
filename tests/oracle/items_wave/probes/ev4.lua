-- ev4: which evolved recipes take the world's poisonous wild berry and mushroom (and harmless ones), at foraging level 0 and 10
local sm = getScriptManager()
local sqf = freeSquare(true)
local function newp() return IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), sqf:getX() + 0.5, sqf:getY() + 0.5, 0) end
local function sig(b)
  local h = 0
  pcall(function() h = b:getHungerChange() end)
  local n = 0
  pcall(function() n = b:getExtraItems():size() end)
  return h * 1000 + n
end
local poisonB, poisonM, okB, okM
for i = 1, 5 do local n = "BerryGeneric" .. i; if instanceItem("Base." .. n):getPoisonPower() > 0 then poisonB = n else okB = okB or n end end
for i = 1, 7 do local n = "MushroomGeneric" .. i; if instanceItem("Base." .. n):getPoisonPower() > 0 then poisonM = n else okM = okM or n end end
ctx.emit({kind = "ev4_types", poisonB = poisonB, poisonM = poisonM, okB = okB, okM = okM})
local ING = {{"poisonB", poisonB}, {"poisonM", poisonM}, {"okB", okB}, {"okM", okM}}
local all = sm:getAllEvolvedRecipesList()
local out = {}
for ri = 0, all:size() - 1 do
  local recipe = all:get(ri)
  local ok0, err0 = pcall(function()
    local baseFull = tostring(recipe:getBaseItem())
    local row = {recipe = recipe:getName(), base = baseFull}
    for _, ing in ipairs(ING) do
      local listed = recipe:getItemsList():get(ing[2]) ~= nil or recipe:getItemsList():get("Base." .. ing[2]) ~= nil
      local res = {}
      for _, lvl in ipairs({0, 10}) do
        local p = newp()
        pcall(function() p:setPerkLevelDebug(Perks.PlantScavenging, lvl) end)
        local base, used = instanceItem(baseFull), instanceItem("Base." .. ing[2])
        local h0 = sig(base)
        local ok, ret = pcall(function() return recipe:addItem(base, used, p) end)
        res[#res + 1] = (math.abs(sig(base) - h0) > 1e-9 or (ok and ret ~= nil)) and 1 or 0
      end
      row[ing[1]] = {listed = listed, lvl0 = res[1], lvl10 = res[2]}
    end
    out[#out + 1] = row
  end)
  if not ok0 then out[#out + 1] = {recipe = tostring(ri), err = tostring(err0)} end
  if ri % 6 == 5 then ctx.tick(1) end
end
ctx.emit({kind = "ev4", rows = out})
ctx.emit({kind = "ev4_done"})
