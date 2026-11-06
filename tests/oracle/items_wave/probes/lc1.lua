-- lc1: the looted-container options: the chance and the diminished-loot percentage the sandbox reports for a world age, and where the rural factor enters.
local opts = getSandboxOptions()
local function setopt(n, v) opts:getOptionByName(n):setValue(v) end
local function rd(f) local ok, v = pcall(f); if ok then return v end return "ERR" end
local wa0 = gt:getWorldAgeHours()
local rows = {}
for _, cfg in ipairs({{25, 90, 0.5}, {50, 90, 0.5}, {25, 30, 0.5}, {25, 90, 0}, {25, 90, 1}, {25, 90, 2}, {100, 100, 0.5}}) do
  setopt("MaximumLooted", cfg[1]); setopt("DaysUntilMaximumLooted", cfg[2]); setopt("RuralLooted", cfg[3])
  for _, days in ipairs({0, 1, 10, 30, 45, 60, 89, 90, 91, 120, 365}) do
    setWorldAge(days * 24 + 3)
    rows[#rows + 1] = {max=cfg[1], untilDays=cfg[2], rural=cfg[3], days=days, chance=rd(function() return opts:getCurrentLootedChance() end), dim=rd(function() return opts:getCurrentDiminishedLootPercentage() end)}
  end
end
setopt("MaximumLooted", 25); setopt("DaysUntilMaximumLooted", 90); setopt("RuralLooted", 0.5)
setWorldAge(wa0)
ctx.emit({kind="looted", rows=rows})
-- the same readings for a square: real squares around the bot and fake squares in the named regions and in none
local squares = {}
squares[#squares + 1] = {label="real_bot_area", sq=cell:getGridSquare(px, py, 0)}
for _, pr in ipairs({{"General", 4000, 3000}, {"General", 5400, 4400}, {"Riverside", 4000, 5100}, {"Rosewood", 7500, 11400}, {"WestPoint", 9600, 6500}, {"Muldraugh", 9600, 8600}, {"MarchRidge", 9600, 12100}, {"Louisville", 11700, 3000}}) do
  local ok, sq = pcall(function() return cell:getOrCreateGridSquare(pr[2], pr[3], 0) end)
  if ok and sq then squares[#squares + 1] = {label=pr[1] .. "@" .. pr[2] .. "," .. pr[3], sq=sq} end
end
local srows = {}
for _, cfg in ipairs({{25, 90, 0.5, 20, 3650}, {25, 90, 1, 20, 3650}, {25, 90, 2, 20, 3650}, {25, 90, 0, 20, 3650}, {50, 90, 1.5, 60, 1000}}) do
  setopt("MaximumLooted", cfg[1]); setopt("DaysUntilMaximumLooted", cfg[2]); setopt("RuralLooted", cfg[3]); setopt("MaximumDiminishedLoot", cfg[4]); setopt("DaysUntilMaximumDiminishedLoot", cfg[5])
  for _, days in ipairs({0, 10, 45, 90, 200, 500, 1000}) do
    setWorldAge(days * 24 + 3)
    for _, q in ipairs(squares) do
      srows[#srows + 1] = {max=cfg[1], untilDays=cfg[2], rural=cfg[3], dmax=cfg[4], duntil=cfg[5], days=days, label=q.label, region=rd(function() return tostring(ItemPicker.getSquareRegion(q.sq)) end),
        chance=rd(function() return opts:getCurrentLootedChance(q.sq) end), dim=rd(function() return opts:getCurrentDiminishedLootPercentage(q.sq) end)}
    end
  end
end
setopt("MaximumLooted", 25); setopt("DaysUntilMaximumLooted", 90); setopt("RuralLooted", 0.5); setopt("MaximumDiminishedLoot", 20); setopt("DaysUntilMaximumDiminishedLoot", 3650)
setWorldAge(wa0)
ctx.emit({kind="looted_sq", rows=srows})
-- anything on the item picker that takes a square and reports a looted state
local names = {}
for _, n in ipairs({"getLootDebugString", "getSquareRegion", "squareHasZone", "containerHasZone", "getZombieDensityFactor", "getAdjustedZombieDensity", "getBaseChanceMultiplier"}) do names[#names + 1] = n .. "=" .. type(ItemPicker[n]) end
ctx.emit({kind="lc1_fns", v=names})
ctx.emit({kind="lc1_done"})
