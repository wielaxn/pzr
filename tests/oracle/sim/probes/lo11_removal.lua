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
  {name="removal_csv", set=function() opt("LootItemRemovalList"):setValue("Base.Socks_Ankle_White,Pillow,Base.Newspaper") end},
  {name="removal_csv_spaces", set=function() opt("LootItemRemovalList"):setValue("Base.Socks_Ankle_White, Base.Pillow ,Newspaper") end},
  {name="removal_semicolon_prefix", set=function() opt("LootItemRemovalList"):setValue("Base.Socks_Ankle_White;Base.Pillow;Base.Newspaper") end},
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
