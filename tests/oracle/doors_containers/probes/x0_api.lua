-- x0: which methods do the door, window, barricade, curtain and thumpable objects offer to Lua (names only)
local ctx = ...
local cell = getCell()
local bot = ctx.player()
local px, py = math.floor(bot:getX()), math.floor(bot:getY())
local sq
for r = 2, 30 do
  for dx = -r, r do for dy = -r, r do
    if not sq and math.max(math.abs(dx), math.abs(dy)) == r then
      local s = cell:getGridSquare(px + dx, py + dy, 0)
      if s and s:isFree(false) and s:isOutside() and s:getObjects():size() <= 1 then sq = s end
    end
  end end
end
local function names(o)
  local t = {}
  local mt = getmetatable(o)
  local idx = mt and mt.__index
  local seen = {}
  local function walk(tb, depth)
    if type(tb) ~= "table" or depth > 4 then return end
    for k, v in pairs(tb) do if type(k) == "string" and type(v) == "function" then t[#t + 1] = k end end
    local m2 = getmetatable(tb)
    if m2 and type(m2.__index) == "table" then walk(m2.__index, depth + 1) end
  end
  walk(idx, 0)
  table.sort(t)
  return table.concat(t, ",")
end
local door = IsoDoor.new(cell, sq, getSprite("fixtures_doors_01_1"), true)
sq:AddSpecialObject(door)
ctx.emit({kind = "api", cls = "IsoDoor", names = names(door)})
local win = IsoWindow.new(cell, sq, getSprite("fixtures_windows_01_1"), true)
ctx.emit({kind = "api", cls = "IsoWindow", names = names(win)})
local th = IsoThumpable.new(cell, sq, "walls_exterior_wooden_01_25", true, {})
ctx.emit({kind = "api", cls = "IsoThumpable", names = names(th)})
local ok, bar = pcall(function() return IsoBarricade.AddBarricadeToObject(door, true) end)
ctx.emit({kind = "api", cls = "IsoBarricade", ok = ok, names = ok and bar and names(bar) or tostring(bar)})
local ok2, cu = pcall(function() return IsoCurtain.new(cell, sq, getSprite("fixtures_windows_curtains_01_0"), true, true) end)
ctx.emit({kind = "api", cls = "IsoCurtain", ok = ok2, names = ok2 and cu and names(cu) or tostring(cu)})
ctx.emit({kind = "api", cls = "IsoGridSquare", names = names(sq)})
ctx.emit({kind = "api", cls = "IsoObject", names = names(sq:getObjects():get(0))})
ctx.emit({kind = "api", cls = "ItemContainer", names = names(ItemContainer.new())})
ctx.emit({kind = "api", cls = "IsoPlayer", names = names(bot)})
ctx.emit({kind = "api", cls = "IsoWorldInventoryObject", names = "n/a"})
ctx.emit({kind = "api", cls = "LosUtil", names = (function() local t = {} for k, v in pairs(LosUtil) do t[#t+1] = tostring(k) end table.sort(t) return table.concat(t, ",") end)()})
