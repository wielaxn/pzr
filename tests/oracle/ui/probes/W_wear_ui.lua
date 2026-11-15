-- context: world
-- Wear and character window facts of the stock client (task WEAR-LIVE): the body damage's parts and thermoregulator that the character window's tabs ask for, the
-- texts of BodyPartType, the textures of the items that have no icon, the entries of the inventory menu for sample items, and the pictures of the window's tabs.
P.wait(60)
local pl = getPlayer()
local bd = pl:getBodyDamage()
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function try(f) local ok, v = pcall(f) if ok then return S(v) end return "err:" .. S(v):sub(1, 60) end

-- 1. BodyPartType texts
for _, n in ipairs({"Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R", "Torso_Upper", "Torso_Lower", "Head", "Neck", "Groin", "UpperLeg_L",
  "UpperLeg_R", "LowerLeg_L", "LowerLeg_R", "Foot_L", "Foot_R", "MAX"}) do
  local t = BodyPartType[n]
  P.emit("bodyparttype", {name = n, tostring = try(function() return BodyPartType.ToString(t) end), display = try(function() return BodyPartType.getDisplayName(t) end),
    index = try(function() return BodyPartType.ToIndex(t) end)})
end

-- 2. the body damage's list of parts
local parts = bd:getBodyParts()
local names = {}
for i = 0, parts:size() - 1 do names[#names + 1] = S(parts:get(i):getType()) end
P.emit("bodyparts", {size = parts:size(), types = table.concat(names, ","), class = S(parts:get(0))})

-- 3. the thermoregulator and what the temperature tab reads
local th = bd:getThermoregulator()
P.emit("thermo", {object = S(th)})
if th then
  local mt = getmetatable(th)
  local fns = {}
  if mt and mt.__index then for k, v in pairs(mt.__index) do if type(v) == "function" then fns[#fns + 1] = k end end end
  table.sort(fns)
  local vals = {}
  for _, k in ipairs(fns) do
    if k:match("^get") or k:match("^is") or k:match("^has") then
      local ok, v = pcall(function() return th[k](th) end)
      if ok then vals[#vals + 1] = k .. "=" .. S(v) end
    end
  end
  P.emit("thermo_values", vals)
  local ui = try(function() return th:getCoreTemperatureUI() end)
  P.emit("thermo_ui", {coreTemperatureUI = ui})
end

-- 4. the moodle panel object and its getters
local m = UIManager.getMoodleUI(0)
P.emit("moodleui", {object = S(m), core = try(function() return m:getCoreTemperatureUI() end)})

-- 5. the items without an icon
for _, kind in ipairs({"Base.MakeUp_Crow", "Base.Bandage_Head", "Base.Wound_Chest_Bite_Male", "Base.M_Beard_Stubble", "Base.Hammer", "Base.Lipstick"}) do
  local it = instanceItem(kind)
  local tex = it:getTex()
  P.emit("item_texture", {item = kind, tex = S(tex), name = try(function() return tex:getName() end), icon = try(function() return it:getIcon() end),
    scriptIcon = try(function() return it:getScriptItem():getIcon() end), split = try(function() return S(tex:splitIcon()) end)})
end

-- 6. the menu entries for sample items
local inv = pl:getInventory()
getPlayerInventory(0):setVisible(true)
for _, kind in ipairs({"Base.Jacket_Black", "Base.Tshirt_DefaultTEXTURE_TINT", "Base.Hat_BaseballCap", "Base.Apple", "Base.Axe", "Base.Pistol", "Base.Bag_ALICEpack",
  "Base.WaterBottle", "Base.Newspaper", "Base.Key1", "Base.Hammer", "Base.Battery", "Base.Lipstick", "Base.WristWatch_Left_ClassicBlack", "Base.Pot", "Base.Bandage"}) do
  local it = inv:AddItem(kind)
  local ok, ctx = pcall(function() return ISInventoryPaneContextMenu.createMenu(0, true, {it}, 300, 300) end)
  local entries = {}
  if ok and type(ctx) == "table" and ctx.options then
    for _, o in ipairs(ctx.options) do entries[#entries + 1] = S(o.name) end
  end
  P.emit("menu", {item = kind, ok = ok, err = ok and "" or S(ctx):sub(1, 80), entries = table.concat(entries, "|")})
  pcall(function() if ctx and ctx.removeFromUIManager then ctx:removeFromUIManager() end end)
end

-- 7. the character window: tabs and pictures
local w = getPlayerInfoPanel(0)
w:setVisible(true)
P.wait(20)
local tabs = {}
for i, v in ipairs(w.panel.viewList) do tabs[#tabs + 1] = S(v.name) end
P.emit("tabs", tabs)
for i, v in ipairs(w.panel.viewList) do
  w.panel:activateView(v.name)
  P.wait(20)
  P.emit("tab", {index = i, name = S(v.name), x = w:getX(), y = w:getY(), w = w:getWidth(), h = w:getHeight()})
  P.shot("tab_" .. i)
end
P.emit("health_text", {damage = try(function() return w.panel.viewList[3].view:getDamageStatusString() end)})
P.done()
