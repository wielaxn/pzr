-- S1 probe 2: items made from scripts (instanceItem): what a new item holds, what is random, what the creation hook does.
-- Server script; receives ctx; one JSON line per observation. Random values are summarised (counts and ranges), never listed.
local ctx = ...
local function E(tag, t) t = t or {} t.tag = tag ctx.emit(t) end
local function B(b) return b and "t" or "f" end
local function g(o, m, ...) local ok, v = pcall(function(...) return o[m](o, ...) end, ...) if ok then return v == nil and "nil" or v end return "err" end
local function sect(fn) local ok, err = pcall(fn) if not ok then ctx.emit({tag = "section_error", err = tostring(err):sub(1, 120)}) end end

-- 1. the common fields of a new item, one item per kind
sect(function()
  local kinds = {
    {"Base.Hammer", "weapon"}, {"Base.Apple", "food"}, {"Base.Candle", "drainable"}, {"Base.Bag_Schoolbag", "container"},
    {"Base.Tshirt_DefaultTEXTURE_TINT", "clothing"}, {"Base.Nails", "normal"}, {"Base.Newspaper", "literature"},
    {"Base.Key1", "key"}, {"Base.WaterBottle", "fluid"}, {"Base.Pistol", "firearm"}, {"Base.Bread", "food2"},
    {"Base.KeyRing", "keyring"}, {"Base.Radio", "radio"}, {"Base.Mov_Generator", "moveable?"}, {"Base.Generator", "generator"},
    {"Base.Hat_Fedora", "hat"}, {"Base.Corpse", "corpse?"}, {"Base.AlarmClock2", "alarm"}, {"Base.Bandage", "bandage"},
  }
  for _, k in ipairs(kinds) do
    local it = instanceItem(k[1])
    if it == nil then E("new.none", {item = k[1]}) else
      E("new.common", {item = k[1], category = g(it, "getCategory"), module = g(it, "getModule"), type = g(it, "getType"), full = g(it, "getFullType"),
        name = g(it, "getName"), display = g(it, "getDisplayName"), displaycat = g(it, "getDisplayCategory"), cond = g(it, "getCondition"), condmax = g(it, "getConditionMax"),
        weight = g(it, "getActualWeight"), scriptweight = g(it, "getWeight"), unequipped = g(it, "getUnequippedWeight"), equipped = g(it, "getEquippedWeight"),
        count = g(it, "getCount"), favorite = B(g(it, "isFavorite") == true), container = tostring(it:getContainer()), world = tostring(it:getWorldItem()),
        slot = g(it, "getAttachedSlot"), slottype = tostring(g(it, "getAttachedSlotType")), jobdelta = g(it, "getJobDelta"),
        isequipped = B(g(it, "isEquipped") == true), worn = B(g(it, "isWorn") == true), cantbeequipped = tostring(g(it, "canBeEquipped")),
        idpositive = B(it:getID() > 0), moddata_empty = B((function() for _ in pairs(it:getModData()) do return false end return true end)()),
        iscookable = tostring(g(it, "isCookable")), tooltip = tostring(g(it, "getTooltip")), uses = tostring(g(it, "getCurrentUses")), usesf = tostring(g(it, "getCurrentUsesFloat")),
        age = tostring(g(it, "getAge")), hunger = tostring(g(it, "getHungChange")), ishot = tostring(g(it, "getHeat"))})
    end
  end
end)

-- 2. type text forms
sect(function()
  local forms = {"Base.Apple", "Apple", "base.apple", "Base.WaterBottleEmpty", "WaterBottleEmpty", "Base.AppleEmpty", "Base.NoSuchThing", "", "Moveables.Moveable", "Base.Mov_Generator"}
  for _, f in ipairs(forms) do
    local ok, it = pcall(function() return instanceItem(f) end)
    local fluid = "n/a"
    if ok and it then local fc = it:getFluidContainer() if fc then fluid = tostring(fc:getAmount()) end end
    E("new.form", {text = f, ok = B(ok), made = ok and it and it:getFullType() or "nil", fluid = fluid})
  end
end)

-- 3. ids: random, not a counter; how many collide in 3000 items
sect(function()
  local seen, dup, mn, mx = {}, 0, 2147483647, 0
  for i = 1, 3000 do local id = instanceItem("Base.Nails"):getID() if seen[id] then dup = dup + 1 end seen[id] = true if id < mn then mn = id end if id > mx then mx = id end end
  E("new.ids", {made = 3000, duplicates = dup, min_ok = B(mn >= 1233423), max_ok = B(mx <= 2146250223 + 1233423)})
end)

-- 4. what is random at creation: palettes of clothing, names of cards, keys, maps, radios, books
sect(function()
  local function distinct(fullType, f, n)
    local seen, cnt = {}, 0
    for i = 1, n do local it = instanceItem(fullType) local ok, v = pcall(f, it) v = ok and tostring(v) or "err" if not seen[v] then seen[v] = true cnt = cnt + 1 end end
    return cnt
  end
  E("rand.clothing_texture", {item = "Base.Tshirt_DefaultTEXTURE_TINT", textures = distinct("Base.Tshirt_DefaultTEXTURE_TINT", function(it) return it:getVisual():getTextureChoice() end, 100),
    tints = distinct("Base.Tshirt_DefaultTEXTURE_TINT", function(it) local t = it:getVisual():getTint(it:getClothingItem()) return t:getRedFloat() .. "," .. t:getGreenFloat() .. "," .. t:getBlueFloat() end, 100)})
  E("rand.keyid", {item = "Base.Key1", keyids = distinct("Base.Key1", function(it) return it:getKeyId() end, 50)})
  E("rand.padlock", {item = "Base.Padlock", keyids = distinct("Base.Padlock", function(it) return it:getKeyId() end, 50)})
  E("rand.idcard", {item = "Base.IDcard", names = distinct("Base.IDcard", function(it) return it:getName() end, 60)})
  E("rand.map", {item = "Base.Map", ids = distinct("Base.Map", function(it) return it:getMapID() end, 60)})
  E("rand.radio", {item = "Base.Radio", channels = distinct("Base.Radio", function(it) return it:getDeviceData():getChannel() end, 60)})
  E("rand.condition", {hammer = distinct("Base.Hammer", function(it) return it:getCondition() end, 50), tshirt = distinct("Base.Tshirt_DefaultTEXTURE_TINT", function(it) return it:getCondition() end, 50)})
end)

-- 5. the creation hook named in the item script (an OnCreate Lua function) runs when the item is made
sect(function()
  local pre = {}
  for _, t in ipairs({"Base.BookCarpentry1", "Base.Newspaper", "Base.Magazine", "Base.FishingRod", "Base.Hat_GasMask", "Base.CrayonRed"}) do
    local ok, it = pcall(function() return instanceItem(t) end)
    if ok and it then
      local keys = {}
      for k, v in pairs(it:getModData()) do keys[#keys + 1] = tostring(k) end
      table.sort(keys)
      E("hook.result", {item = t, name = g(it, "getName"), moddata_keys = table.concat(keys, ","), pages = tostring(g(it, "getNumberOfPages")), initialised = tostring(g(it, "isInitialised"))})
    else E("hook.none", {item = t}) end
  end
end)

-- 6. new drainable and fluid values
sect(function()
  for _, t in ipairs({"Base.Candle", "Base.Matches", "Base.Lighter", "Base.WaterBottle", "Base.PetrolCan", "Base.Battery", "Base.Pen"}) do
    local it = instanceItem(t)
    if it then
      local fc = it:getFluidContainer()
      E("new.drain", {item = t, uses = tostring(g(it, "getCurrentUses")), max = tostring(g(it, "getMaxUses")), delta = tostring(g(it, "getUseDelta")), weight = it:getActualWeight(),
        fluid = fc and (tostring(fc:getAmount()) .. "/" .. tostring(fc:getCapacity())) or "none"})
    end
  end
end)

-- 7. all scripts: the numbers of kinds a creation returns (counts of the build's items by the class their instance has)
sect(function()
  local all = getScriptManager():getAllItems()
  local kinds, n, none = {}, 0, 0
  for i = 0, all:size() - 1 do
    local s = all:get(i)
    local ft = s:getFullName()
    local ok, it = pcall(function() return instanceItem(ft) end)
    n = n + 1
    if ok and it then local k = tostring(it:getCategory()) kinds[k] = (kinds[k] or 0) + 1 else none = none + 1 end
  end
  local keys = {}
  for k in pairs(kinds) do keys[#keys + 1] = k end
  table.sort(keys)
  local parts = {}
  for _, k in ipairs(keys) do parts[#parts + 1] = k .. "=" .. kinds[k] end
  E("new.all", {scripts = n, not_made = none, by_category = table.concat(parts, ",")})
end)
