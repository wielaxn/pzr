-- context: world
-- More of the character window and item menu facts of the stock client (task WEAR-LIVE): the thermal nodes of the body the temperature tab draws, the ammo and
-- magazine types of a pistol (what the item menu's insert entry calls on them), and the two icon textures of a few items.
P.wait(60)
local pl = getPlayer()
local th = pl:getBodyDamage():getThermoregulator()
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function members(obj)
  local fns = {}
  local mt = getmetatable(obj)
  if mt and mt.__index then for k, v in pairs(mt.__index) do if type(v) == "function" then fns[#fns + 1] = k end end end
  table.sort(fns)
  return fns
end
local function values(obj, fns)
  local out = {}
  for _, k in ipairs(fns) do
    if k:match("^get") or k:match("^is") or k:match("^has") then
      local ok, v = pcall(function() return obj[k](obj) end)
      if ok then out[#out + 1] = k .. "=" .. S(v) end
    end
  end
  return out
end
for _, n in ipairs({"Hand_L", "Torso_Upper", "Head", "Foot_R", "Groin", "UpperLeg_L"}) do
  local node = th:getNodeForType(BodyPartType[n])
  local fns = node and members(node) or {}
  P.emit("node", {type = n, object = S(node), class = node and S(getmetatable(node) and "meta" or "nometa") or "nil", functions = table.concat(fns, ","), values = values(node, fns)})
end
local pistol = instanceItem("Base.Pistol")
local at = pistol:getAmmoType()
local fns = at and members(at) or {}
P.emit("ammotype", {value = S(at), type = type(at), functions = table.concat(fns, ","), values = values(at, fns), magazine = S(pistol:getMagazineType()),
  maxAmmo = S(pistol:getMaxAmmo()), clip = S(pistol:getClipSize())})
local lip = instanceItem("Base.Lipstick")
P.emit("lipstick", {makeUpType = S(lip:getMakeUpType()), props = S(pcall(function() return lip:getProperties() end)), displayCategory = S(lip:getDisplayCategory())})
for _, kind in ipairs({"Base.Hammer", "Base.Jacket_Black", "Base.WaterBottle"}) do
  local it = instanceItem(kind)
  local t = it:getTex()
  local ok, icon = pcall(function() return t:splitIcon() end)
  P.emit("icons", {item = kind, tex = S(t), w = t:getWidth(), h = t:getHeight(), icon = ok and S(icon) or "err", iw = ok and icon:getWidth() or -1, ih = ok and icon:getHeight() or -1})
end
P.done()
