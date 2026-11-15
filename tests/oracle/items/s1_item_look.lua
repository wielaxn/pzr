-- S1 probe 8: the colour and blood members of items that the inventory's item menu reads (getColorInfo, getColor, getBloodClothingType) and
-- the colour channel getters beside them, for clothes of different kinds and for items that are not clothes.
-- Server script (tools/oracle/sim.py --script tests/oracle/items/s1_item_look.lua --id s1_item_look --bot); receives ctx; one JSON line per
-- observation. The same file must run on our host with the same lines (tests/oracle/items/check_s1.py --probe s1_item_look compares them).
local ctx = ...
local function E(tag, t) t = t or {} t.tag = tag ctx.emit(t) end
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function call(o, m, ...) local ok, v = pcall(function(...) return o[m](o, ...) end, ...) if ok then return v == nil and "nil" or v end return "err" end
local function channels(c)
  if c == nil or c == "nil" or c == "err" then return S(c) end
  local out = {}
  for _, m in ipairs({"getR", "getG", "getB", "getA"}) do out[#out + 1] = S(call(c, m)) end
  return table.concat(out, ",")
end
local function list(l)
  if l == nil or l == "nil" or l == "err" then return S(l) end
  local out = {}
  for i = 0, l:size() - 1 do out[#out + 1] = S(l:get(i)) end
  return l:size() .. ":" .. table.concat(out, ",")
end

local KINDS = {"Base.Jacket_Black", "Base.Tshirt_DefaultTEXTURE_TINT", "Base.Trousers_Denim", "Base.Shoes_Random", "Base.Hat_BaseballCap",
  "Base.Vest_BulletPolice", "Base.Dress_Long", "Base.Socks_Long", "Base.Bag_Schoolbag", "Base.Hammer", "Base.Apple", "Base.Axe", "Base.Gloves_LeatherGloves", "Base.Glasses_Normal"}
for _, full in ipairs(KINDS) do
  local ok, item = pcall(function() return instanceItem(full) end)
  if not ok or not item then E("look.item", {item = full, err = "no item"}) else
    local info = call(item, "getColorInfo")
    local color = call(item, "getColor")
    local infotext, colortext = channels(info), channels(color)
    -- a tint drawn at creation (clothes with a colour range): only its shape is compared
    local r, g, b, a = infotext:match("^([^,]+),([^,]+),([^,]+),([^,]+)$")
    if r and a == "1" and infotext ~= "1,1,1,1" then infotext, colortext, info, color = "tint", "tint", "tint", "tint" end
    E("look.item", {item = full, info = infotext, infoclass = S(info), color = colortext, colorclass = S(color),
      red = S(call(item, "getColorRed")), green = S(call(item, "getColorGreen")), blue = S(call(item, "getColorBlue")),
      custom = S(call(item, "isCustomColor")), blood = list(call(item, "getBloodClothingType")),
      bloody = S(call(item, "isBloody")), bloodlevel = S(call(item, "getBloodLevel"))})
  end
end

-- the colour after the setters: the info follows the channels and the channels follow setColor
local item = instanceItem("Base.Jacket_Black")
call(item, "setColorRed", 0.25) call(item, "setColorGreen", 0.5) call(item, "setColorBlue", 0.75)
E("look.setchannels", {info = channels(call(item, "getColorInfo")), color = channels(call(item, "getColor")), custom = S(call(item, "isCustomColor"))})
local ok, color = pcall(function() return Color.new(0.1, 0.2, 0.3, 0.4) end)
if ok then
  call(item, "setColor", color)
  E("look.setcolor", {info = channels(call(item, "getColorInfo")), color = channels(call(item, "getColor")), red = S(call(item, "getColorRed")),
    green = S(call(item, "getColorGreen")), blue = S(call(item, "getColorBlue")), custom = S(call(item, "isCustomColor"))})
end
-- two calls give the same object or two
local a, b = call(item, "getColorInfo"), call(item, "getColorInfo")
E("look.identity", {same = S(a == b)})
-- changing the returned colour does not (or does) change the item
local copy = call(item, "getColorInfo")
if copy ~= "nil" and copy ~= "err" then
  call(copy, "setRGB", 0.9, 0.9, 0.9)
  E("look.mutate", {red = S(call(item, "getColorRed")), info = channels(call(item, "getColorInfo"))})
end

-- the colour of a clothing item against the tint its visual holds: the same three numbers or not (items made twice, the draws are random)
for _, full in ipairs({"Base.Tshirt_DefaultTEXTURE_TINT", "Base.Trousers_Denim", "Base.Dress_Long", "Base.Shoes_Random", "Base.Jacket_Black"}) do
  local same, total = 0, 0
  for _ = 1, 8 do
    local ok, it = pcall(function() return instanceItem(full) end)
    if ok and it then
      local info = call(it, "getColorInfo")
      local vok, tint = pcall(function() return it:getVisual():getTint(it:getClothingItem()) end)
      total = total + 1
      if vok and info ~= "err" and info ~= "nil" then
        local a, b = channels(info), S(call(tint, "getRedFloat")) .. "," .. S(call(tint, "getGreenFloat")) .. "," .. S(call(tint, "getBlueFloat")) .. ",1"
        if a == b then same = same + 1 end
      end
    end
  end
  E("look.tintmatch", {item = full, same = same, total = total})
end

-- the global that puts a module in front of an item type
for _, case in ipairs({{"Base", "Axe"}, {"Base", "Base.Axe"}, {"Foo", "Bar.Baz"}, {"", "Axe"}, {"Base", ""}, {"Base", "a.b.c"}}) do
  local ok, v = pcall(function() return moduleDotType(case[1], case[2]) end)
  E("look.moduledot", {module = case[1], type = case[2], result = ok and S(v) or "err", ok = ok})
end
for _, case in ipairs({"nilmodule", "niltype", "nilboth"}) do
  local ok, v = pcall(function()
    if case == "nilmodule" then return moduleDotType(nil, "Axe") elseif case == "niltype" then return moduleDotType("Base", nil) end
    return moduleDotType(nil, nil)
  end)
  E("look.moduledot", {case = case, result = ok and S(v) or "err", ok = ok})
end
-- what the item types the script names resolve to (the extra types of a hat or a jacket)
local ok, hat = pcall(function() return instanceItem("Base.Hat_BaseballCap") end)
if ok and hat then
  local extra = call(hat, "getClothingItemExtra")
  local out = {}
  if extra ~= "nil" and extra ~= "err" then for i = 0, extra:size() - 1 do out[#out + 1] = S(extra:get(i)) end end
  E("look.extra", {item = "Base.Hat_BaseballCap", extra = table.concat(out, ","), module = S(call(hat, "getModule")), type = S(call(hat, "getType"))})
end

-- the health of a body part of the player's body (the item menu's equip entry reads it for the hands)
do
  local ok, bd = pcall(function() return ctx.player():getBodyDamage() end)
  if ok and bd then
    for _, part in ipairs({"Hand_L", "Hand_R", "Head", "Torso_Upper", "Foot_L"}) do
      local ok2, bp = pcall(function() return bd:getBodyPart(BodyPartType[part]) end)
      local vals = {}
      if ok2 and bp then for _, m in ipairs({"getHealth", "HasInjury", "bandaged", "getBleedingTime", "getScratchTime", "isDeepWounded", "getPain"}) do vals[#vals + 1] = m .. "=" .. S(call(bp, m)) end end
      E("look.bodypart", {part = part, ok = ok2, vals = table.concat(vals, " ")})
    end
  end
end

-- where the 0.8 of the discomfort comes from: the script item's own value, the instance's, and the instance after a setter
for _, full in ipairs({"Base.AthleticCup", "Base.Apron_BBQ", "Base.Jacket_Black"}) do
  local ok, it = pcall(function() return instanceItem(full) end)
  if ok and it then
    local si = call(it, "getScriptItem")
    local before = S(call(it, "getDiscomfortModifier"))
    local set = pcall(function() it:setDiscomfortModifier(0.5) end)
    E("look.discomfort", {item = full, script = (si ~= "nil" and si ~= "err") and S(call(si, "getDiscomfortModifier")) or "none", instance = before,
      set_ok = set, after_set = S(call(it, "getDiscomfortModifier"))})
  end
end
