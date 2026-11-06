-- lo10: sandbox loot options. Phase 1: which option governs each item (every loot-type option set to its own value, then each item's modifier read).
-- Phase 2: item frequencies of first fills under option variants for a few containers.
local ctx = ...
local N = 3000
local p = ctx.player()
local cell = getCell()
local px, py = math.floor(p:getX()), math.floor(p:getY())
local so = getSandboxOptions()
local function opt(n) return so:getOptionByName(n) end
local TYPEOPTS = {"OtherLootNew","FoodLootNew","WeaponLootNew","RangedWeaponLootNew","AmmoLootNew","CannedFoodLootNew","LiteratureLootNew","SurvivalGearsLootNew","MedicalLootNew","MechanicsLootNew","ClothingLootNew","ContainerLootNew","KeyLootNew","MediaLootNew","MementoLootNew","CookwareLootNew","MaterialLootNew","FarmingLootNew","ToolLootNew","SkillBookLoot","RecipeResourceLoot"}
local saved = {}
for _, n in ipairs(TYPEOPTS) do saved[n] = opt(n):getValue() end
saved.RollsMultiplier = opt("RollsMultiplier"):getValue()
saved.LootItemRemovalList = opt("LootItemRemovalList"):getValue()
saved.MaximumDiminishedLoot = opt("MaximumDiminishedLoot"):getValue()
saved.DaysUntilMaximumDiminishedLoot = opt("DaysUntilMaximumDiminishedLoot"):getValue()
saved.RuralLooted = opt("RuralLooted"):getValue()
saved.ZombiePopLootEffect = opt("ZombiePopLootEffect"):getValue()
saved["ZombieConfig.PopulationMultiplier"] = opt("ZombieConfig.PopulationMultiplier"):getValue()
saved.Zombies = opt("Zombies"):getValue()
local function restore()
  for n, v in pairs(saved) do opt(n):setValue(v) end
  ItemPicker.InitSandboxLootSettings()
end
-- phase 1
local names = {}
local function note(d)
  if type(d) ~= "table" then return end
  if type(d.items) == "table" then for i = 1, #d.items, 2 do if type(d.items[i]) == "string" then names[d.items[i]] = true end end end
  if type(d.junk) == "table" then note(d.junk) end
  if type(d.bags) == "table" then note(d.bags) end
end
for _, rv in pairs(Distributions[1]) do
  if type(rv) == "table" then
    if rv.rolls then note(rv) else for _, cv in pairs(rv) do if type(cv) == "table" then note(cv) end end end
  end
end
for _, d in pairs(ProceduralDistributions.list) do note(d) end
local nk = {}
for n in pairs(names) do nk[#nk + 1] = n end
table.sort(nk)
for k, n in ipairs(TYPEOPTS) do opt(n):setValue(0.05 + 0.1 * (k - 1)) end
ItemPicker.InitSandboxLootSettings()
local chunk, i = {}, 0
for _, n in ipairs(nk) do
  local ok, m = pcall(function() return ItemPicker.getLootModifier(n) end)
  chunk[#chunk + 1] = {n, ok and m or -1}
  if #chunk == 300 then ctx.emit({kind="typemap", rows=chunk}); chunk = {}; ctx.tick(1) end
end
if #chunk > 0 then ctx.emit({kind="typemap", rows=chunk}) end
ctx.emit({kind="typeopts", opts=TYPEOPTS, values=(function() local t = {} for k = 1, #TYPEOPTS do t[k] = 0.05 + 0.1 * (k - 1) end return t end)()})
restore()
-- phase 2
local reps = {}
for x = px - 40, px + 40 do for y = py - 40, py + 40 do
  local sq = cell:getGridSquare(x, y, 0)
  if sq and sq:getRoom() and not reps[sq:getRoom():getName()] then reps[sq:getRoom():getName()] = sq end
end end
local want = {{"bedroom","dresser"},{"kitchen","counter"},{"kitchen","fridge"},{"livingroom","shelves"},{"bathroom","counter"},{"garagestorage","metal_shelves"},{"bedroom","wardrobe"}}
local function sqInfo(sq)
  local sprites = {}
  local objs = sq:getObjects()
  for i = 0, objs:size() - 1 do local sp = objs:get(i):getSprite() if sp and sp:getName() then sprites[#sprites + 1] = sp:getName() end end
  return sprites
end
local function runSet(variant)
  for _, pr in ipairs(want) do
    local sq = reps[pr[1]]
    if sq then
      local rd = sq:getRoom():getRoomDef()
      local c = ItemContainer.new(pr[2], sq, nil)
      c:setSourceGrid(sq)
      local tally, hist = {}, {}
      for k = 1, N do
        rd:getProceduralSpawnedContainer():clear()
        ItemPicker.fillContainer(c, p)
        local items = c:getItems()
        hist[tostring(items:size())] = (hist[tostring(items:size())] or 0) + 1
        for j = 0, items:size() - 1 do local t = items:get(j):getFullType(); tally[t] = (tally[t] or 0) + 1 end
        c:removeAllItems()
      end
      ctx.emit({kind="pair", variant=variant, room=pr[1], cont=pr[2], n=N, tally=tally, hist=hist, cap=c:getCapacity(), sprites=sqInfo(sq), zones={}, brooms={}})
      ctx.tick(1)
    end
  end
end
local gt = getGameTime()
local variants = {
  {name="default", set=function() end},
  {name="food2_other02", set=function() opt("FoodLootNew"):setValue(2.0); opt("OtherLootNew"):setValue(0.2) end},
  {name="clothing0_tool3", set=function() opt("ClothingLootNew"):setValue(0); opt("ToolLootNew"):setValue(3.0) end},
  {name="rolls2", set=function() opt("RollsMultiplier"):setValue(2.0) end},
  {name="rolls0p5", set=function() opt("RollsMultiplier"):setValue(0.5) end},
  {name="rolls1p5", set=function() opt("RollsMultiplier"):setValue(1.5) end},
  {name="removal", set=function() opt("LootItemRemovalList"):setValue("Base.Socks_Ankle_White;Pillow;Base.Newspaper") end},
  {name="zombies_normal", set=function() opt("ZombieConfig.PopulationMultiplier"):setValue(1.0) end},
  {name="zombies_none_enum", set=function() opt("Zombies"):setValue(6); opt("ZombieConfig.PopulationMultiplier"):setValue(1.0) end},
  {name="zombies_enum4_mult1", set=function() opt("Zombies"):setValue(4); opt("ZombieConfig.PopulationMultiplier"):setValue(1.0) end},
  {name="age1000", set=function() gt:setNightsSurvived(1000) end},
  {name="age1000_rural2", set=function() gt:setNightsSurvived(1000); opt("RuralLooted"):setValue(2.0) end},
  {name="age3650_max100", set=function() gt:setNightsSurvived(3650); opt("MaximumDiminishedLoot"):setValue(100); opt("RuralLooted"):setValue(2.0) end},
  {name="age1000_max100_days1000", set=function() gt:setNightsSurvived(1000); opt("MaximumDiminishedLoot"):setValue(100); opt("DaysUntilMaximumDiminishedLoot"):setValue(2000); opt("RuralLooted"):setValue(2.0) end},
  {name="zedeffect10", set=function() opt("ZombiePopLootEffect"):setValue(10) end},
}
local nights0, tod0 = gt:getNightsSurvived(), gt:getTimeOfDay()
for _, v in ipairs(variants) do
  restore()
  gt:setNightsSurvived(nights0); gt:setTimeOfDay(tod0)
  v.set()
  ItemPicker.InitSandboxLootSettings()
  ctx.emit({kind="variant", name=v.name, ageHours=gt:getWorldAgeHours()})
  runSet(v.name)
end
restore()
gt:setNightsSurvived(nights0); gt:setTimeOfDay(tod0)
ctx.emit({kind="done"})
