-- pf7: more vehicle kinds for the seat rules, a crash on occupants, and zombies on the climber's square (made with the constructor and put on the square).
local function g(o, f, ...) local args = {...}; local ok, v = pcall(function() return o[f](o, unpack(args)) end) if ok then return v end return "err:" .. tostring(v) end
local function try_spawn(name)
  local last = ""
  for k = 0, 40 do
    local sq = getCell():getGridSquare(math.floor(bot:getX()) + 5 + 5 * (k % 6), math.floor(bot:getY()) + 8 + 6 * math.floor(k / 6), 0)
    if sq then
      local ok, v = pcall(function() return addVehicleDebug(name, IsoDirections.N, nil, sq) end)
      if ok and v then
        last = "vehicle mass " .. tostring(v:getMass())
        if v:getMass() > 0 then return v, last end
        pcall(function() v:permanentlyRemove() end)
      else last = tostring(v) end
    end
  end
  return nil, last
end
local names = {"Base.PickUpTruck", "Base.PickUpVan", "Base.StepVan", "Base.OffRoad", "Base.SportsCar", "Base.CarTaxi", "Base.Van", "Base.VanSeats", "Base.SUV", "Base.ModernCar", "Base.CarStationWagon", "Base.CarLuxury", "Base.SmallCar02"}
for _, name in ipairs(names) do
  breathe()
  local v, why = try_spawn(name)
  if not v then ctx.emit({kind = "veh2", name = name, spawned = false, why = why}) else
    ctx.tick(1)
    local n = g(v, "getMaxPassengers")
    local info = {kind = "veh2", name = name, spawned = true, maxpass = n, seats = {}}
    for s = 0, (type(n) == "number" and n or 0) - 1 do
      local p = newp()
      local sd = {seat = s, installed = g(v, "isSeatInstalled", s), dist0 = g(v, "getEnterSeatDistance", s, v:getX(), v:getY()), enter = g(v, "enter", s, p), seatOf = g(v, "getSeat", p)}
      local q = newp()
      sd.enter_occupied = g(v, "enter", s, q)       -- a second character into the taken seat
      sd.p_after = g(v, "getSeat", p); sd.q_after = g(v, "getSeat", q)
      sd.exit_q = g(v, "exit", q)
      g(v, "exit", p)
      info.seats[#info.seats + 1] = sd
    end
    local sw = {}
    for a = 0, (type(n) == "number" and n or 0) - 1 do for b = 0, (type(n) == "number" and n or 0) - 1 do
      if a ~= b and g(v, "canSwitchSeat", a, b) == true then sw[#sw + 1] = a .. ">" .. b end
    end end
    info.switch = table.concat(sw, " ")
    ctx.emit(info)
    if name == "Base.PickUpTruck" or name == "Base.CarStationWagon" then
      local protection = g(v:getScript(), "getPlayerDamageProtection")
      ctx.emit({kind = "crash_info", name = name, protection = protection})
      local PARTSL = {"Hand_L","Hand_R","ForeArm_L","ForeArm_R","UpperArm_L","UpperArm_R","Torso_Upper","Torso_Lower","Head","Neck","Groin","UpperLeg_L","UpperLeg_R","LowerLeg_L","LowerLeg_R","Foot_L","Foot_R"}
      for _, dmg in ipairs({5, 20, 41, 50, 71, 100, 150}) do
        local n2, parts_hit, deep, frac, scr, glass, lost = 40, 0, 0, 0, 0, 0, 0
        local p = newp()
        g(v, "enter", 0, p)
        for i = 1, n2 do
          breathe()
          p:getBodyDamage():RestoreToFullHealth()
          local bd = p:getBodyDamage()
          local h0 = bd:getHealth()
          local ok, e = pcall(function() v:addRandomDamageFromCrash(p, dmg) end)
          if not ok then ctx.emit({kind = "crash_err", err = tostring(e)}) break end
          lost = lost + (h0 - bd:getHealth())
          for _, nm in ipairs(PARTSL) do
            local bp = bd:getBodyPart(BodyPartType[nm])
            if bp:getHealth() < 99.99 then parts_hit = parts_hit + 1 end
            if bp:isDeepWounded() then deep = deep + 1 end
            if bp:getFractureTime() > 0 then frac = frac + 1 end
            if bp:scratched() then scr = scr + 1 end
            if bp:haveGlass() then glass = glass + 1 end
          end
        end
        ctx.emit({kind = "crash", name = name, dmg = dmg, n = n2, mean_health_lost = lost / n2, mean_parts_hurt = parts_hit / n2, deep = deep, fracture = frac, scratch = scr, glass = glass})
      end
    end
    pcall(function() v:permanentlyRemove() end)
  end
end
-- zombies on the climber's square
do
  local bx, by = math.floor(bot:getX()) + 3, math.floor(bot:getY()) + 14
  local sq = getCell():getGridSquare(bx, by, 0)
  if sq then
    for nz = 0, 3 do
      local p = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bx + 0.5, by + 0.5, 0)
      for k, v in pairs({Fitness = 5, Strength = 5, Nimble = 5}) do p:setPerkLevelDebug(Perks[k], v) end
      local made = {}
      for i = 1, nz do
        local ok, z = pcall(function() return IsoZombie.new(nil) end)
        if ok and z then
          pcall(function() z:setX(bx + 0.5); z:setY(by + 0.5); z:setZ(0); z:setCurrent(sq); z:addToWorld() end)
          made[#made + 1] = z
        end
      end
      ctx.tick(1)
      ctx.emit({kind = "climb", label = "zombies_ctor_" .. nz, made = #made, onsq = sq:getMovingObjects():size(), penalty = p:nearbyZombieClimbPenalty(), score = p:getClimbingFailChanceFloat()})
      for _, z in ipairs(made) do pcall(function() z:removeFromWorld(); z:removeFromSquare() end) end
    end
  end
end
ctx.emit({kind = "end"})
