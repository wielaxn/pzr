-- fp1: fireplace and stove objects made from tile sprites: fuel, heat, power use; world radio battery drain.
local ctx = ...
local cell = getCell()
local gt = getGameTime()
local bot = ctx.player()
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({kind = "try", label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local px, py = math.floor(bot:getX()), math.floor(bot:getY())
local outs = {}
for r = 3, 40 do
  for dx = -r, r, 2 do for dy = -r, r, 2 do
    if math.max(math.abs(dx), math.abs(dy)) == r then
      local sq = cell:getGridSquare(px + dx, py + dy, 0)
      if sq and sq:isFree(false) and sq:isOutside() and not sq:isInARoom() and #outs < 60 then outs[#outs + 1] = sq end
    end
  end end
end
local function make(sprite, sq)
  local o
  local ok, e = pcall(function() o = IsoObject.getNew(sq, sprite, nil, false) end)
  if not o then ok, e = pcall(function() o = IsoObject.new(cell, sq, sprite) end) end
  if o then pcall(function() sq:AddSpecialObject(o) end) end
  return o, ok, e
end
local made = {}
local list = {{"fireplace", "crafted_01_26"}, {"brazier", "crafted_02_42"}, {"woodstove", "appliances_cooking_01_16"}, {"stove", "appliances_cooking_01_0"}, {"microwave", "appliances_cooking_01_24"}, {"tv", "appliances_television_01_0"}, {"radio", "appliances_com_01_0"}, {"fridge", "appliances_refrigeration_01_0"}, {"dryer", "appliances_laundry_01_12"}}
for i, e in ipairs(list) do
  local o, ok, err = make(e[2], outs[i * 3] or outs[i])
  made[e[1]] = o
  ctx.emit({kind = "made", name = e[1], sprite = e[2], ok = ok, class = o and tostring(o:getObjectName()) or "nil", str = tostring(o), err = (not o) and tostring(err) or ""})
end
local fp = made.fireplace
if fp then
  local w = {}
  for _, m in ipairs({"addFuel", "getFuelAmount", "useFuel", "getTemperature", "isSmouldering", "hasFuel", "isLit", "setLit", "setActivated", "isActivated", "Activated", "extinguish", "setFuelAmount", "isTemperatureChanging", "Toggle", "getHeatSource"}) do w[#w + 1] = m .. "=" .. type(fp[m]) end
  ctx.emit({kind = "fpapi", v = table.concat(w, " ")})
end
