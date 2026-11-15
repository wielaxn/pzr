-- lt7 (set LT7_ONLY to a flag set key and LT7_FROM, LT7_TO to a range of item scripts in a script joined before it to run a part): the state of one item of every item type right after a fill, by list flags (plain, worn, trash, shop).
-- One synthetic certain-item list per item type in the generic table, a stand-in container on a free outdoor square. Our own harness code.
local D = Distributions[1]
D.all = D.all or {}
local N = 100
local function rd(f) local ok, v = pcall(f); if ok then return v end return nil end
local sm = getScriptManager()
local all = sm:getAllItems()
local FLAGSETS = {
  {key="plain", flags={}},
  {key="worn", flags={isWorn=true}},
  {key="trash", flags={isTrash=true}},
  {key="shop", flags={isShop=true}},
  {key="rotten", flags={isRotten=true}},
  {key="cookfood", flags={cookFood=true}},
  {key="canburn", flags={canBurn=true}},
}
local only = LT7_ONLY
if only then
  local keep = {}
  for _, fs in ipairs(FLAGSETS) do if fs.key == only then keep[#keep + 1] = fs end end
  FLAGSETS = keep
end
setWorldAge(3)
local sq = freeSquare(true)
local names = {}
for i = (LT7_FROM or 0), math.min(all:size(), LT7_TO or all:size()) - 1 do
  local nm = all:get(i):getFullName()
  local keep = true
  if LT7_CLASSES then
    local ok, it = pcall(instanceItem, nm)
    local cls = ok and it and string.gsub(tostring(it:getClass()), "^class zombie%.inventory%.types%.", "") or "?"
    keep = LT7_CLASSES[cls] == true
  end
  if keep then names[#names + 1] = nm end
end
ctx.emit({kind="lt7_sq", ok=sq ~= nil, n=#names, total=all:size()})
for _, fs in ipairs(FLAGSETS) do
  for i, nm in ipairs(names) do
    local dist = {rolls=1, items={nm, 100000}, junk={rolls=1, items={}}}
    for k, v in pairs(fs.flags) do dist[k] = v end
    D.all["pzrx_" .. fs.key .. "_" .. i] = dist
  end
end
ItemPicker.Parse()
local function mean(t) local s = 0 for _, v in ipairs(t) do s = s + v end return #t > 0 and s / #t or nil end
for _, fs in ipairs(FLAGSETS) do
  for i, nm in ipairs(names) do
    local cont = "pzrx_" .. fs.key .. "_" .. i
    local c = ItemContainer.new(cont, sq, nil)
    c:setSourceGrid(sq)
    c:setCapacity(200)
    local conds, uses, ages, hung, wet = {}, {}, {}, {}, {}
    local n, rotten, cooked, burnt, cls, cmax, ammo, other = 0, 0, 0, 0, nil, nil, {}, {}
    local fluid = {}
    for k = 1, N do
      c:removeAllItems()
      ItemPicker.fillContainer(c, bot)
      local items = c:getItems()
      for j = 0, items:size() - 1 do
        local it = items:get(j)
        if it:getFullType() == nm then
          n = n + 1
          cls = cls or string.gsub(tostring(it:getClass()), "^class zombie%.inventory%.types%.", "")
          cmax = cmax or it:getConditionMax()
          local v = it:getCondition(); conds[#conds + 1] = v
          if cls == "DrainableComboItem" then uses[#uses + 1] = it:getCurrentUsesFloat() end
          if cls == "Food" then
            ages[#ages + 1] = it:getAge(); hung[#hung + 1] = it:getHungChange()
            if it:isRotten() then rotten = rotten + 1 end
            if it:isCooked() then cooked = cooked + 1 end
            if it:isBurnt() then burnt = burnt + 1 end
          end
          if cls == "Clothing" then wet[#wet + 1] = it:getWetness() end
          if cls == "HandWeapon" then ammo[#ammo + 1] = it:getCurrentAmmoCount() end
        end
      end
    end
    local lt, eq1, atmax = 0, 0, 0
    for _, v in ipairs(conds) do
      if cmax and v < cmax then lt = lt + 1 end
      if v <= 1 then eq1 = eq1 + 1 end
      if cmax and v >= cmax then atmax = atmax + 1 end
    end
    local ult = 0
    for _, v in ipairs(uses) do if v < 0.999 then ult = ult + 1 end end
    ctx.emit({kind="lt7", fs=fs.key, t=nm, cls=cls, n=n, cmax=cmax, condlt=lt, cond1=eq1, condmean=mean(conds), uses=#uses, usedlt=ult, usedmean=mean(uses),
      agemean=mean(ages), hung=mean(hung), wet=mean(wet), rotten=rotten, cooked=cooked, burnt=burnt, ammo=mean(ammo)})
  end
end
ctx.emit({kind="lt7_done"})
