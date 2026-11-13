-- S1 probe 5: what a new item holds, for every item script of the build (one line per script), and what the random and fixed draws of
-- creation give. Run on the stock server and on our host; tests/oracle/items/check_s1.py --probe s1_snapshot compares them (rows of random
-- creation are compared by their shape).
-- Server script; receives ctx; one JSON line per observation.
local ctx = ...
local function E(tag, t) t = t or {} t.tag = tag ctx.emit(t) end
local function g(o, m, ...) local ok, v = pcall(function(...) return o[m](o, ...) end, ...) if ok then return v == nil and "nil" or v end return "err" end
local function sect(fn) local ok, err = pcall(fn) if not ok then ctx.emit({tag = "section_error", err = tostring(err):sub(1, 120)}) end end

local FAMILY = {"AnimalInventoryItem", "AlarmClockClothing", "AlarmClock", "Clothing", "Food", "DrainableComboItem", "ComboItem", "HandWeapon", "InventoryContainer",
  "KeyRing", "Key", "Literature", "MapItem", "Moveable", "Radio", "WeaponPart"}

local function classes_of(it)
  local t = {}
  for _, name in ipairs(FAMILY) do
    local ok, v = pcall(instanceof, it, name)
    if ok and v then t[#t + 1] = name end
  end
  return table.concat(t, ",")
end

local function keys_of(tbl)
  local keys = {}
  for k in pairs(tbl) do keys[#keys + 1] = tostring(k) end
  table.sort(keys)
  return table.concat(keys, ",")
end

local function fluid_of(it)
  local fc = g(it, "getFluidContainer")
  if fc == "nil" or fc == "err" then return "none" end
  local primary = g(fc, "getPrimaryFluid")
  local name = (primary ~= "nil" and primary ~= "err") and tostring(g(primary, "getFluidTypeString")) or "-"
  return tostring(fc:getAmount()) .. "/" .. tostring(fc:getCapacity()) .. "/" .. name .. "/" .. tostring(g(fc, "isInitialFluidsIsRandom"))
end

-- 1. one line per script: the values of a new item
sect(function()
  local all = getScriptManager():getAllItems()
  for i = 0, all:size() - 1 do
    local script = all:get(i)
    local full = script:getFullName()
    local ok, it = pcall(function() return instanceItem(full) end)
    if not ok or not it then E("snap.none", {item = full}) else
      E("snap", {item = full, classes = classes_of(it), category = g(it, "getCategory"), displaycat = g(it, "getDisplayCategory"), module = g(it, "getModule"), type = g(it, "getType"),
        name = g(it, "getName"), display = g(it, "getDisplayName"), cond = g(it, "getCondition"), condmax = g(it, "getConditionMax"),
        weight = g(it, "getActualWeight"), scriptweight = g(it, "getWeight"), unequipped = g(it, "getUnequippedWeight"), equipped = g(it, "getEquippedWeight"),
        count = g(it, "getCount"), uses = tostring(g(it, "getCurrentUses")), usesf = tostring(g(it, "getCurrentUsesFloat")), maxuses = tostring(g(it, "getMaxUses")),
        tooltip = tostring(g(it, "getTooltip")), cantbeequipped = tostring(g(it, "canBeEquipped")), bodylocation = tostring(g(it, "getBodyLocation")),
        cookable = tostring(g(it, "isCookable")), initialised = tostring(g(it, "isInitialised")), fluid = fluid_of(it), moddata = keys_of(it:getModData()),
        hook = tostring(g(script, "getLuaCreate")), age = tostring(g(it, "getAge")), pages = tostring(g(it, "getNumberOfPages")), keyid = tostring(g(it, "getKeyId"))})
    end
  end
end)

-- 2. the fluid a new item with a random choice starts with: how often each fluid is picked in 400 new items
sect(function()
  for _, full in ipairs({"Base.WaterBottle", "Base.WhiskeyFull", "Base.PopBottle", "Base.HairDyeBlack"}) do
    local counts, amounts = {}, {}
    for i = 1, 400 do
      local it = instanceItem(full)
      local fc = it and g(it, "getFluidContainer")
      if fc and fc ~= "nil" and fc ~= "err" then
        local primary = g(fc, "getPrimaryFluid")
        local name = (primary ~= "nil" and primary ~= "err") and tostring(g(primary, "getFluidTypeString")) or "-"
        counts[name] = (counts[name] or 0) + 1
        amounts[#amounts + 1] = g(fc, "getAmount")
      end
    end
    local names = {}
    for k in pairs(counts) do names[#names + 1] = k end
    table.sort(names)
    local parts = {}
    for _, k in ipairs(names) do parts[#parts + 1] = k .. "=" .. counts[k] end
    table.sort(amounts)
    E("snap.fluidpick", {item = full, picks = table.concat(parts, ","), min = amounts[1] or "nil", max = amounts[#amounts] or "nil"})
  end
end)

-- 3. fixed and drawn values of the kinds with state of their own
sect(function()
  local function keyid(full) return tostring(g(instanceItem(full), "getKeyId")) end
  E("snap.keys", {key1_a = keyid("Base.Key1"), key1_b = keyid("Base.Key1"), padlock_a = keyid("Base.Padlock"), padlock_b = keyid("Base.Padlock"),
    carkey = keyid("Base.CarKey"), blank = keyid("Base.Key_Blank"), combination = keyid("Base.CombinationPadlock"), keypadlock = keyid("Base.KeyPadlock")})
  local lo, hi, distinct, seen = 2147483647, -1, 0, {}
  for i = 1, 400 do
    local id = tonumber(g(instanceItem("Base.Padlock"), "getKeyId"))
    if id then
      if id < lo then lo = id end
      if id > hi then hi = id end
      if not seen[id] then seen[id] = true distinct = distinct + 1 end
    end
  end
  E("snap.padlockrange", {n = 400, distinct = distinct, min = lo, max = hi})
  E("snap.map", {mapid = tostring(g(instanceItem("Base.Map"), "getMapID"))})
  local radio = instanceItem("Base.RadioBlack")
  local dd = radio and g(radio, "getDeviceData") or "nil"
  E("snap.radio", {channel = (dd ~= "nil" and dd ~= "err") and tostring(g(dd, "getChannel")) or tostring(dd), classes = classes_of(radio)})
end)

-- 4. the mod data of the items whose new instance has some, key and value
sect(function()
  for _, full in ipairs({"Base.WaterBottle", "Base.Generator", "Base.Bandage", "Base.Newspaper", "Base.Magazine", "Base.FishingRod", "Base.Hat_GasMask", "Base.BucketEmpty",
    "Base.TestWaterMug", "Base.Saucepan", "Base.WhiteCrappie", "Base.IDcard", "Base.BookCarpentry1", "Base.CrayonRed"}) do
    local it = instanceItem(full)
    local parts = {}
    local md = it and it:getModData() or {}
    local keys = {}
    for key in pairs(md) do keys[#keys + 1] = tostring(key) end
    table.sort(keys)
    for _, key in ipairs(keys) do parts[#parts + 1] = key .. "=" .. tostring(md[key]) .. ":" .. type(md[key]) end
    E("snap.moddata", {item = full, data = table.concat(parts, ";")})
  end
end)

-- 5. a drawn tint of clothing: the spread of 200 new T-shirts (the red, green and blue channels)
sect(function()
  local lo, hi, sum = {1, 1, 1}, {0, 0, 0}, {0, 0, 0}
  local seen, n = {}, 0
  for i = 1, 200 do
    local it = instanceItem("Base.Tshirt_DefaultTEXTURE_TINT")
    local t = it:getVisual():getTint(it:getClothingItem())
    local c = {t:getRedFloat(), t:getGreenFloat(), t:getBlueFloat()}
    for j = 1, 3 do if c[j] < lo[j] then lo[j] = c[j] end if c[j] > hi[j] then hi[j] = c[j] end sum[j] = sum[j] + c[j] end
    seen[c[1] .. "," .. c[2] .. "," .. c[3]] = true
    n = n + 1
  end
  local distinct = 0
  for _ in pairs(seen) do distinct = distinct + 1 end
  E("snap.tint", {n = n, distinct = distinct, min = lo[1] .. "," .. lo[2] .. "," .. lo[3], max = hi[1] .. "," .. hi[2] .. "," .. hi[3],
    mean = (sum[1] / n) .. "," .. (sum[2] / n) .. "," .. (sum[3] / n),
    texture = tostring(instanceItem("Base.Tshirt_DefaultTEXTURE_TINT"):getVisual():getTextureChoice()),
    base = tostring(instanceItem("Base.Tshirt_DefaultTEXTURE_TINT"):getVisual():getBaseTexture())})
end)
