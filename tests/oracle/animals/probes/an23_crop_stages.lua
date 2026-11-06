-- an23: crop stage durations, sowing luck and harvest yields without stepping the clock (the shipped growth call is made directly with the system's hour counter moved to the due hour).
local ctx = ...
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local gt = getGameTime()
local so = getSandboxOptions()
local sys = SFarmingSystem.instance
local Cmd = SFarmingSystemCommands
local names = {}
for k in pairs(farming_vegetableconf.props) do names[#names + 1] = k end
table.sort(names)
local sq
for dx = 3, 24 do for dy = 3, 24 do
  local s = cell:getGridSquare(bx + dx, by + dy, 0)
  if not sq and s and s:isOutside() and s:getObjects():size() == 1 and s:TreatAsSolidFloor() then sq = s end
end end
local args = {x = sq:getX(), y = sq:getY(), z = 0, skill = 0}
local function setopt(name, v) local o = so:getOptionByName(name) o:setValue(v) pcall(function() so:applySettings() end) end
local function newPlant(name, skill)
  args.typeOfSeed = name
  args.skill = skill or 0
  pcall(function() Cmd.plow(p, args) end)
  pcall(function() Cmd.seed(p, args) end)
  return sys:getLuaObjectAt(sq:getX(), sq:getY(), 0)
end
local function stages(pl)
  local seq = {}
  pl.waterLvl = 100
  for i = 1, 14 do
    local before = sys.hoursElapsed
    local due = pl.nextGrowing
    if pl.state ~= "seeded" then break end
    seq[#seq + 1] = {pl.nbOfGrow, (due or 0) - before}
    local nb = pl.nbOfGrow
    sys.hoursElapsed = due
    pl.waterLvl = 100
    pcall(function() sys:growPlant(pl, nil, true) end)
    if pl.nbOfGrow == nb or pl.hasVegetable or pl.state ~= "seeded" then seq[#seq + 1] = {pl.nbOfGrow, -1, pl.state, pl.hasVegetable, pl.hasSeed} break end
  end
  return seq
end
local REPS = 8
local function survey(label, crops, months)
  for _, m in ipairs(months) do
    gt:setMonth(m)
    for _, name in ipairs(crops) do
      local runs = {}
      for r = 1, REPS do
        local base = sys.hoursElapsed
        local pl = newPlant(name)
        if pl then
          local first = {cursed = pl.cursed, bonus = pl.bonusYield, health = pl.health, wneed = pl.waterNeeded, nb = pl.nbOfGrow, next = pl.nextGrowing - base}
          local seq = stages(pl)
          runs[#runs + 1] = {first = first, seq = seq}
        end
        sys.hoursElapsed = base
      end
      ctx.emit({tag = "stages", label = label, month = m, crop = name, runs = runs})
    end
  end
end
survey("default", names, {0, 3, 6, 9})
-- options on a few crops
local subset = {"Carrots", "Tomato", "Corn", "Radishes", "Potatoes"}
for _, v in ipairs({1, 2, 4, 5}) do setopt("Farming", v) survey("Farming=" .. v, subset, {6}) end
setopt("Farming", 3)
for _, v in ipairs({0.5, 2, 4}) do setopt("FarmingSpeedNew", v) survey("FarmingSpeedNew=" .. v, subset, {6}) end
setopt("FarmingSpeedNew", 1)
setopt("PlantGrowingSeasons", false) survey("seasons off", subset, {0, 6}) setopt("PlantGrowingSeasons", true)
-- yields: final stage reached, harvest with the bot's inventory, three health levels
gt:setMonth(6)
local inv = p:getInventory()
local function countItems()
  local t = {}
  local items = inv:getItems()
  for i = 0, items:size() - 1 do local ty = items:get(i):getFullType() t[ty] = (t[ty] or 0) + 1 end
  return t
end
local function clearInv() local items = inv:getItems() for i = items:size() - 1, 0, -1 do local it = items:get(i) if it:getFullType():find("^Base%.") and not it:isEquipped() then end end end
for _, name in ipairs(names) do
  local out = {}
  for _, hl in ipairs({30, 60, 100}) do
    local counts = {}
    for r = 1, 6 do
      local pl = newPlant(name)
      if pl then
        stages(pl)
        pl.health = hl
        pl.aphidLvl = 0 pl.slugsLvl = 0
        local b = countItems()
        local ok, err = pcall(function() sys:harvest(pl, p) end)
        local a = countItems()
        local diff = {}
        for ty, n in pairs(a) do local d = n - (b[ty] or 0) if d ~= 0 then diff[ty] = d end end
        counts[#counts + 1] = {ok = ok, got = diff, veg = pl.hasVegetable, state = pl.state}
      end
    end
    out[#out + 1] = {health = hl, counts = counts}
  end
  local p0 = farming_vegetableconf.props[name]
  ctx.emit({tag = "yield", crop = name, runs = out})
end
ctx.emit({tag = "done"})
