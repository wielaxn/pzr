-- clothing helpers, joined after the shared helpers of the fire / power / fluids probes (tests/oracle/fire_power_fluids/probes/lib.lua:
-- ctx, cell, gt, so, bot, try, opt, setclock, OUT and INN lists of free squares around the bot)
local function set_m(m) gt:setMultiplier(1.0) gt:setMultiplier(m / gt:getMultiplier()) end
local function newp(dx, dy, sq)
  if sq then return IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), sq:getX() + 0.5, sq:getY() + 0.5, 0) end
  return IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), bot:getX() + (dx or 3), bot:getY() + (dy or 0), 0)
end
local function wear(p, full)
  local it = instanceItem(full)
  p:getInventory():AddItem(it)
  p:setWornItem(it:getBodyLocation(), it)
  return it
end
local function list_names(l)
  local t = {}
  if l then for i = 0, l:size() - 1 do t[#t + 1] = tostring(l:get(i)) end end
  return table.concat(t, ",")
end
