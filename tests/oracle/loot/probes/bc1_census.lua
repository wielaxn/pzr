-- bc1: census of the buildings around the bot (rooms, flags and the traces randomized stories leave) right after the first load. Our own harness code.
-- Run in several sessions with different SurvivorHouseChance (1 never, 3 default, 7 always tries), --sandbox Zombies=3 so that story zombies exist.
local function rd(f) local ok, v = pcall(f); if ok then return v end return nil end
ctx.tick(60)
local RADIUS = 70
local seen, defs = {}, {}
for x = px - RADIUS, px + RADIUS, 2 do for y = py - RADIUS, py + RADIUS, 2 do
  local sq = cell:getGridSquare(x, y, 0)
  local b = sq and sq:getBuilding()
  if b then
    local d = b:getDef()
    local key = d:getX() .. "," .. d:getY()
    if not seen[key] then seen[key] = true; defs[#defs + 1] = d end
  end
end end
local rows = {}
for _, d in ipairs(defs) do
  local f = {x=d:getX(), y=d:getY(), w=d:getW(), h=d:getH(), rooms=d:getRoomsNumber(),
    streamed=rd(function() return d:isFullyStreamedIn() end), allExplored=rd(function() return d:isAllExplored() end), alarmed=rd(function() return d:isAlarmed() end),
    rural=rd(function() return d:isRural() end), shop=rd(function() return d:isShop() end), resid=rd(function() return d:isResidential() end), keys=rd(function() return d:getKeySpawned() end),
    newchunk=rd(function() return d:isAnyChunkNewlyLoaded() end), visited=rd(function() return d:isHasBeenVisited() end)}
  local names = {}
  local rl = d:getRooms()
  for i = 0, rl:size() - 1 do local rm = rl:get(i); names[#names + 1] = rd(function() return rm:getName() end) end
  f.roomnames = names
  local doors, dopen, dint, wins, wsmash, wbar, wopen, zeds, bodies, fires, floorItems, tp, contItems, conts, barr, dlocked, ddestroyed, nExplored = 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
  for z = rd(function() return d:getMinLevel() end) or 0, rd(function() return d:getMaxLevel() end) or 0 do
    for x = d:getX() - 1, d:getX2() + 1 do for y = d:getY() - 1, d:getY2() + 1 do
      local sq = cell:getGridSquare(x, y, z)
      if sq then
        local os = sq:getObjects()
        for i = 0, os:size() - 1 do
          local o = os:get(i)
          if instanceof(o, "IsoDoor") then
            doors = doors + 1
            if o:IsOpen() then dopen = dopen + 1 end
            if rd(function() return o:isLocked() end) then dlocked = dlocked + 1 end
            if rd(function() return o:isDestroyed() end) then ddestroyed = ddestroyed + 1 end
            if not rd(function() return o:isExteriorDoor(nil) end) then dint = dint + 1 end
          elseif instanceof(o, "IsoWindow") then
            wins = wins + 1
            if rd(function() return o:isSmashed() end) then wsmash = wsmash + 1 end
            if rd(function() return o:isBarricaded() end) then wbar = wbar + 1 end
            if o:IsOpen() then wopen = wopen + 1 end
          elseif instanceof(o, "IsoBarricade") then barr = barr + 1
          end
          for c = 0, (rd(function() return o:getContainerCount() end) or 0) - 1 do
            local cont = o:getContainerByIndex(c)
            conts = conts + 1
            local items = cont:getItems()
            contItems = contItems + items:size()
            if cont:isExplored() then nExplored = nExplored + 1 end
            for k = 0, items:size() - 1 do if items:get(k):getType() == "ToiletPaper" then tp = tp + 1 end end
          end
        end
        if sq:haveFire() then fires = fires + 1 end
        local wo = sq:getWorldObjects(); floorItems = floorItems + wo:size()
        for k = 0, wo:size() - 1 do if wo:get(k):getItem():getType() == "ToiletPaper" then tp = tp + 1 end end
        bodies = bodies + sq:getStaticMovingObjects():size()
        local mo = sq:getMovingObjects()
        for i = 0, mo:size() - 1 do if instanceof(mo:get(i), "IsoZombie") then zeds = zeds + 1 end end
      end
    end end
  end
  f.doors, f.doorsOpen, f.doorsInterior, f.doorsLocked, f.doorsDestroyed = doors, dopen, dint, dlocked, ddestroyed
  f.windows, f.windowsSmashed, f.windowsBarricaded, f.windowsOpen, f.barricades = wins, wsmash, wbar, wopen, barr
  f.zombies, f.corpses, f.fires, f.floorItems, f.toiletPaper, f.containerItems, f.containers, f.containersExplored = zeds, bodies, fires, floorItems, tp, contItems, conts, nExplored
  rows[#rows + 1] = f
end
ctx.emit({kind="bc1", bot={px, py}, n=#rows, opts={shc=rd(function() return so:getOptionByName("SurvivorHouseChance"):getValue() end), zombies=rd(function() return so:getOptionByName("Zombies"):getValue() end),
  apo=rd(function() return so:getOptionByName("TimeSinceApo"):getValue() end)}, wa=gt:getWorldAgeHours(), rows=rows})
ctx.emit({kind="bc1_done"})
