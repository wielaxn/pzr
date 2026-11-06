-- fi5: what sets the energy offset of a new fire: floor tile, flags and objects of 150 outdoor and indoor squares, one fire each, put out at once
local FLAGS = {"vegitation", "burning", "burntOut", "unflamable", "solidfloor", "exterior", "water", "trans"}
local function flags(sprite)
  local t = {}
  for _, f in ipairs(FLAGS) do
    local ok, v = pcall(function() return sprite:getProperties():Is(IsoFlagType[f]) end)
    if ok and v then t[#t + 1] = f end
  end
  return table.concat(t, ",")
end
local done = 0
local function probeSquare(sq, tag)
  local row = {kind = "off", tag = tag, floor = floorname(sq), objs = objnames(sq)}
  local fl = sq:getFloor()
  if fl then pcall(function() row.fflags = flags(fl:getSprite()) end) end
  pcall(function() IsoFireManager.StartFire(cell, sq, true, 100, 500) end)
  local fi = sq:getFire()
  row.have = tostring(fi ~= nil)
  if fi then row.energy = fi:getEnergy(); row.life = fi:getLife() end
  pcall(function() sq:stopFire() end)
  ctx.emit(row)
end
for i, sq in ipairs(OUT) do
  if i % 2 == 1 and done < 110 then done = done + 1; probeSquare(sq, "out") end
end
for i, sq in ipairs(INN) do
  if i % 3 == 1 and i < 90 then probeSquare(sq, "in") end
end
