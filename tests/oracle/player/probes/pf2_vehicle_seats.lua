-- pf2: a character entering, sitting in, switching and leaving the seats of several vehicle scripts (the engine calls the shipped timed actions make).
-- Needs tests/oracle/injury/probes/lib.lua first.
local function spawn_car(name, k0)
  for k = k0 or 0, 60 do
    local sq = getCell():getGridSquare(math.floor(bot:getX()) + 4 + 4 * (k % 8), math.floor(bot:getY()) + 4 * math.floor(k / 8), 0)
    if sq then
      local ok, v = pcall(function() return addVehicleDebug(name, IsoDirections.N, nil, sq) end)
      if ok and v and v:getMass() > 0 then return v end
      if ok and v then pcall(function() v:permanentlyRemove() end) end
    end
  end
  return nil
end
local function g(o, f, ...) local args = {...}; local ok, v = pcall(function() return o[f](o, unpack(args)) end) if ok then return v end return "err:" .. tostring(v) end
local names = {"Base.CarNormal", "Base.SmallCar", "Base.PickUpTruck", "Base.PickUpVan", "Base.StepVan", "Base.OffRoad", "Base.SportsCar", "Base.CarTaxi", "Base.VanSpecial", "Base.ModernCar", "Base.SUV"}
for _, name in ipairs(names) do
  breathe()
  local v = spawn_car(name)
  if not v then ctx.emit({kind = "veh", name = name, spawned = false}) else
    ctx.tick(1)
    local n = g(v, "getMaxPassengers")
    local info = {kind = "veh", name = name, spawned = true, maxpass = n, script = g(v:getScript(), "getName"), stopped = g(v, "isStopped"), seats = {}}
    for s = 0, (type(n) == "number" and n or 0) - 1 do
      local sd = {seat = s, installed = g(v, "isSeatInstalled", s), occupied = g(v, "isSeatOccupied", s), dist0 = g(v, "getEnterSeatDistance", s, v:getX(), v:getY()),
                  container = tostring(g(v, "getPartForSeatContainer", s) ~= nil)}
      local pos = g(v, "getPassengerPosition", s, "inside")
      sd.hasInside = tostring(pos ~= nil and type(pos) ~= "string")
      local p = newp()
      p:setX(v:getX()); p:setY(v:getY() + 2)
      sd.enterBlocked = g(v, "isEnterBlocked", p, s)
      sd.exitBlocked = g(v, "isExitBlocked", s)
      sd.enter = g(v, "enter", s, p)
      sd.vehicleAfter = tostring(p:getVehicle() ~= nil)
      sd.seatOf = g(v, "getSeat", p)
      sd.occAfter = g(v, "isSeatOccupied", s)
      sd.isDriver = g(v, "isDriver", p)
      sd.driverIsP = tostring(v:getDriver() == p)
      sd.collidable = g(p, "isCollidable")
      sd.seated = g(p, "isSeatedInVehicle")
      -- the same seat again with a second character
      local q = newp()
      sd.enter2 = g(v, "enter", s, q)
      sd.q_vehicle = tostring(q:getVehicle() ~= nil)
      -- one update in the seat
      local e0 = p:getStats():get(CharacterStat.ENDURANCE)
      p:getStats():set(CharacterStat.ENDURANCE, 0.5)
      for i = 1, 5 do p:update() end
      sd.endur_after5 = p:getStats():get(CharacterStat.ENDURANCE)
      sd.exit = g(v, "exit", p)
      sd.vehicleAfterExit = tostring(p:getVehicle() ~= nil)
      sd.collidableAfterExit = g(p, "isCollidable")
      sd.seatAfterExit = g(v, "getSeat", p)
      info.seats[#info.seats + 1] = sd
    end
    -- switch matrix with the driver seat taken
    local sw = {}
    for a = 0, (type(n) == "number" and n or 0) - 1 do for b = 0, (type(n) == "number" and n or 0) - 1 do
      if a ~= b then sw[#sw + 1] = a .. ">" .. b .. ":" .. tostring(g(v, "canSwitchSeat", a, b)) end
    end end
    info.switch = table.concat(sw, " ")
    -- switching an occupant
    if type(n) == "number" and n >= 2 then
      local p = newp()
      g(v, "enter", 0, p)
      local ok = g(v, "canSwitchSeat", 0, 1)
      info.sw01_can = ok
      if ok == true then g(v, "switchSeat", p, 1); info.sw01_seat = g(v, "getSeat", p); info.sw01_occ0 = g(v, "isSeatOccupied", 0); info.sw01_occ1 = g(v, "isSeatOccupied", 1) end
      g(v, "exit", p)
    end
    ctx.emit(info)
    pcall(function() v:permanentlyRemove() end)
  end
end

-- damage to a seated occupant from a crash (the vehicle's own routine, called with a damage value)
do
  local v = spawn_car("Base.CarNormal", 8)
  if v then
    ctx.tick(1)
    local protection = g(v:getScript(), "getPlayerDamageProtection")
    ctx.emit({kind = "crash_info", protection = protection})
    local PARTSL = {"Hand_L","Hand_R","ForeArm_L","ForeArm_R","UpperArm_L","UpperArm_R","Torso_Upper","Torso_Lower","Head","Neck","Groin","UpperLeg_L","UpperLeg_R","LowerLeg_L","LowerLeg_R","Foot_L","Foot_R"}
    for _, dmg in ipairs({5, 20, 41, 50, 71, 100, 150}) do
      local n, parts_hit, deep, frac, scr, glass, lost, hurt = 40, 0, 0, 0, 0, 0, 0, 0
      for i = 1, n do
        breathe()
        local p = newp()
        g(v, "enter", 1, p)
        local bd = p:getBodyDamage()
        local h0 = bd:getHealth()
        local ok, e = pcall(function() v:addRandomDamageFromCrash(p, dmg) end)
        if not ok then ctx.emit({kind = "crash_err", err = tostring(e)}) break end
        lost = lost + (h0 - bd:getHealth())
        local hit = 0
        for _, nm in ipairs(PARTSL) do
          local bp = bd:getBodyPart(BodyPartType[nm])
          if bp:getHealth() < 99.99 then hit = hit + 1 end
          if bp:isDeepWounded() then deep = deep + 1 end
          if bp:getFractureTime() > 0 then frac = frac + 1 end
          if bp:scratched() then scr = scr + 1 end
          if bp:haveGlass() then glass = glass + 1 end
        end
        hurt = hurt + hit
        g(v, "exit", p)
      end
      ctx.emit({kind = "crash", dmg = dmg, n = n, mean_health_lost = lost / n, mean_parts_hurt = hurt / n, deep = deep, fracture = frac, scratch = scr, glass = glass})
    end
    pcall(function() v:permanentlyRemove() end)
  end
end
ctx.emit({kind = "end"})
