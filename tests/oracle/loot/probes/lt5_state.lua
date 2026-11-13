-- lt5: the state an item has when a fill spawns it (condition, uses, age, cooked and burnt flags, rot, wetness, ammunition), by the flags of the list.
-- Synthetic lists in the generic table, certain items (chance far above 10,000), stand-in containers on a free outdoor square.
-- Our own harness code; joined after items_wave/probes/lib.lua.
local D = Distributions[1]
D.all = D.all or {}
local N = 300
local function rd(f) local ok, v = pcall(f); if ok then return v end return nil end
local ITEMS = {"Base.Hammer", "Base.Axe", "Base.Pistol", "Base.Lighter", "Base.Battery", "Base.Apple", "Base.Steak", "Base.TinnedBeans", "Base.Bread", "Base.Tshirt_DefaultTEXTURE", "Base.Jacket_Padded", "Base.WaterBottleEmpty", "Base.Bag_Schoolbag", "Base.Screwdriver", "Base.Candle"}
local FLAGSETS = {
  {key="plain",    flags={}},
  {key="trash",    flags={isTrash=true}},
  {key="worn",     flags={isWorn=true}},
  {key="rotten",   flags={isRotten=true}},
  {key="cookfood", flags={cookFood=true}},
  {key="canburn",  flags={canBurn=true}},
  {key="noautoage",flags={noAutoAge=true}},
  {key="shop",     flags={isShop=true}},
  {key="onlyone",  flags={onlyOne=true}},
  {key="noammo",   flags={dontSpawnAmmo=true}},
  {key="gunstore", flags={gunStorage=true}},
}
local wa0 = gt:getWorldAgeHours()
setWorldAge(3)   -- food age at spawn depends on the age of the world: the main part runs at 3 hours, the age part below varies it
local sq = freeSquare(true)
ctx.emit({kind="lt5_sq", ok=sq ~= nil, wa0=wa0, wa=gt:getWorldAgeHours()})
local function fieldsOf(it)
  local s = {t=it:getFullType()}
  local function g(n, f) local v = rd(f); if v ~= nil then s[n] = v end end
  g("cond", function() return it:getCondition() end)
  g("condmax", function() return it:getConditionMax() end)
  g("used", function() return it:getCurrentUsesFloat() end)
  g("age", function() return it:getAge() end)
  g("offage", function() return it:getOffAge() end)
  g("offagemax", function() return it:getOffAgeMax() end)
  g("rotten", function() return it:isRotten() end)
  g("cooked", function() return it:isCooked() end)
  g("burnt", function() return it:isBurnt() end)
  g("hunger", function() return it:getHungChange() end)
  g("basehunger", function() return it:getBaseHunger() end)
  g("wet", function() return it:getWetness() end)
  g("dirt", function() return it:getDirtyness() end)
  g("ammo", function() return it:getCurrentAmmoCount() end)
  g("fluid", function() return it:getFluidContainer() ~= nil and it:getFluidContainer():getAmount() or -1 end)
  g("heat", function() return it:getHeat() end)
  g("n", function() return it:getContainer() and it:getContainer():getItems():size() end)
  return s
end
for _, fs in ipairs(FLAGSETS) do
  local cont = "pzrs_" .. fs.key
  local flat = {}
  for _, n in ipairs(ITEMS) do flat[#flat + 1] = n; flat[#flat + 1] = 100000 end
  local dist = {rolls=1, items=flat, junk={rolls=1, items={}}}
  for k, v in pairs(fs.flags) do dist[k] = v end
  D.all[cont] = dist
end
ItemPicker.Parse()
for _, fs in ipairs(FLAGSETS) do
  local cont = "pzrs_" .. fs.key
  local c = ItemContainer.new(cont, sq, nil)
  c:setSourceGrid(sq)
  c:setCapacity(200)
  local rows = {}
  for k = 1, N do
    c:removeAllItems()
    ItemPicker.fillContainer(c, bot)
    local items = c:getItems()
    for i = 0, items:size() - 1 do rows[#rows + 1] = fieldsOf(items:get(i)) end
  end
  ctx.emit({kind="lt5_rows", flagset=fs.key, n=N, rows=rows})
end
-- food state against the world age: plain list and the no-auto-age list
local FOODS = {"Base.Apple", "Base.Bread", "Base.Steak", "Base.TinnedBeans", "Base.Cheese", "Base.Egg", "Base.Carrots"}
local function foodFill(key, n)
  local cont = "pzrf_" .. key
  local flat = {}
  for _, f in ipairs(FOODS) do flat[#flat + 1] = f; flat[#flat + 1] = 100000 end
  local dist = {rolls=1, items=flat, junk={rolls=1, items={}}}
  if key == "noautoage" then dist.noAutoAge = true end
  D.all[cont] = dist
  ItemPicker.Parse()
  local c = ItemContainer.new(cont, sq, nil)
  c:setSourceGrid(sq); c:setCapacity(200)
  local rows = {}
  for k = 1, n do
    c:removeAllItems()
    ItemPicker.fillContainer(c, bot)
    local items = c:getItems()
    for i = 0, items:size() - 1 do rows[#rows + 1] = fieldsOf(items:get(i)) end
  end
  return rows
end
for _, hrs in ipairs({3, 24 * 2, 24 * 5, 24 * 10, 24 * 30, 24 * 100, 24 * 365}) do
  setWorldAge(hrs)
  for _, key in ipairs({"plain", "noautoage"}) do
    ctx.emit({kind="lt5_age", key=key, wa=gt:getWorldAgeHours(), rows=foodFill(key, 200)})
  end
end
setWorldAge(wa0)
ctx.emit({kind="lt5_done"})
