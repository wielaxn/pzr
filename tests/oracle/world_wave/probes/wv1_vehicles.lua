-- wv1: vehicles (server side only). V1 type-name chances; V2 start success by engine quality and by battery, tank, temperature; V3 key in the ignition at spawn;
-- V4 engine loudness against the muffler; V5 when mass is recomputed; V6 lock-broken flag of the doors; V7 windshield damage on a reused car; V8 zombie health by toughness.
local function vspawn(name, k0)
  for k = (k0 or 0), (k0 or 0) + 80 do
    local sq = cell:getGridSquare(px + 4 + 3 * (k % 10), py + 3 * math.floor(k / 10), 0)
    if sq then
      local veh = addVehicleDebug(name, IsoDirections.N, nil, sq)
      if veh and veh:getMass() > 0 then return veh, k end
      if veh then pcall(function() veh:permanentlyRemove() end) end
    end
  end
  return nil
end
local function vremove(veh) pcall(function() veh:permanentlyRemove() end) end

section("V0_globals", function()
  local keys = {}
  for k, v in pairs(_G) do
    if type(k) == "string" and (string.find(k, "Vehicle") or string.find(k, "Profession")) then keys[#keys + 1] = k .. ":" .. type(v) end
  end
  table.sort(keys)
  ctx.emit({kind = "v0_globals", v = table.concat(keys, " ")})
  -- the data the spawn path may use, as the running game holds it
  local function dump(name, t, depth)
    if type(t) ~= "table" or depth > 3 then return end
    local parts = {}
    local n = 0
    for k, v in pairs(t) do
      n = n + 1
      if n > 60 then break end
      if type(v) == "table" then parts[#parts + 1] = tostring(k) .. "={" .. (function() local s = {} local m = 0 for kk, vv in pairs(v) do m = m + 1 if m > 12 then break end s[#s + 1] = tostring(kk) .. "=" .. (type(vv) == "table" and "{..}" or tostring(vv)) end return table.concat(s, ",") end)() .. "}"
      else parts[#parts + 1] = tostring(k) .. "=" .. tostring(v) end
    end
    ctx.emit({kind = "v0_dump", name = name, v = table.concat(parts, " ")})
  end
  for _, nm in ipairs({"ProfessionVehicles", "VehicleDistributions", "VehicleZoneDistribution"}) do dump(nm, _G[nm], 0) end
end)

section("V1_alias", function()
  local names = {"CarLightsPolice", "PickUpVanBuilder", "PickUpVanLightsCarpenter", "PickUpVanLightsPolice", "PickUpVanMetalworker", "RaceCarBurnt", "StepVan_Mechanic",
    "VanBuilder", "VanCarpenter", "VanGardener", "VanMechanic", "VanMetalworker", "VanSeats_Mural"}
  local N = 500
  for _, name in ipairs(names) do
    local got, keys = {}, 0
    for rep = 1, N do
      local veh = vspawn("Base." .. name, (rep % 8) * 10)
      if veh then
        local g = veh:getScriptName()
        got[g] = (got[g] or 0) + 1
        if veh:isKeysInIgnition() then keys = keys + 1 end
        vremove(veh)
      end
      if rep % 25 == 0 then ctx.tick(1) end
    end
    ctx.emit({kind = "v1_alias", asked = name, n = N, keys = keys, got = got})
  end
end)

section("V3_keys", function()
  local names = {"CarNormal", "SmallCar", "VanMail", "PickUpTruck", "SportsCar", "OffRoad", "StepVan", "CarStationWagon"}
  for _, name in ipairs(names) do
    local keys, n = 0, 0
    local byzone = {}
    for rep = 1, 400 do
      local veh = vspawn("Base." .. name, (rep % 8) * 10)
      if veh then
        n = n + 1
        local zone = "none"
        pcall(function() local z = getWorld():getMetaGrid():getZoneAt(math.floor(veh:getX()), math.floor(veh:getY()), 0); if z then zone = tostring(z:getType()) end end)
        byzone[zone] = byzone[zone] or {0, 0}
        byzone[zone][2] = byzone[zone][2] + 1
        if veh:isKeysInIgnition() then keys = keys + 1; byzone[zone][1] = byzone[zone][1] + 1 end
        vremove(veh)
      end
      if rep % 25 == 0 then ctx.tick(1) end
    end
    local zs = {}
    for z, c in pairs(byzone) do zs[#zs + 1] = z .. "=" .. c[1] .. "/" .. c[2] end
    ctx.emit({kind = "v3_keys", name = name, n = n, keys = keys, zones = table.concat(zs, " ")})
  end
end)

section("V4_loudness", function()
  local names = {"CarNormal", "SmallCar", "VanMail", "PickUpTruck", "SportsCar", "OffRoad", "StepVan", "CarStationWagon", "PickUpVan", "SUV", "CarTaxi", "LuxuryCar"}
  for _, name in ipairs(names) do
    for rep = 1, 40 do
      local veh = vspawn("Base." .. name, (rep % 8) * 10)
      if veh then
        local mu = veh:getPartById("Muffler")
        local item = mu and mu:getInventoryItem() or nil
        local sc = veh:getScript()
        local sl = -1
        pcall(function() sl = sc:getEngineLoudness() end)
        ctx.emit({kind = "v4_spawn", name = name, loud = veh:getEngineLoudness(), scriptloud = sl, mu = item and item:getFullType() or "none", mucond = item and item:getCondition() or -1,
          partcond = mu and mu:getCondition() or -1, partloud = mu and mu:getEngineLoudness() or -1, eq = veh:getEngineQuality(), power = veh:getEnginePower()})
        if rep == 1 then
          -- change the muffler and read again
          local rows = {}
          for _, c in ipairs({100, 50, 10, 0}) do
            if mu then mu:setCondition(c) end
            ctx.tick(2)
            rows[#rows + 1] = c .. ":" .. veh:getEngineLoudness()
          end
          if mu and item then pcall(function() mu:setInventoryItem(nil) end) end
          ctx.tick(2)
          rows[#rows + 1] = "removed:" .. veh:getEngineLoudness()
          ctx.emit({kind = "v4_change", name = name, rows = table.concat(rows, " ")})
        end
        vremove(veh)
      end
    end
  end
end)

section("V5_mass", function()
  local veh = vspawn("Base.CarNormal", 0)
  if veh then
    local function m(tag) ctx.emit({kind = "v5_mass", tag = tag, mass = veh:getMass(), initial = veh:getInitialMass()}) end
    m("spawn")
    local trunk = veh:getPartById("TrunkDoor") and veh:getPartById("TruckBed") or veh:getPartById("TruckBed")
    local tb = veh:getPartById("TruckBed")
    local cont = tb and tb:getItemContainer() or nil
    if cont then
      for i = 1, 6 do cont:AddItem("Base.Axe") end
      m("after_add_same_update"); ctx.tick(1); m("after_add_1"); ctx.tick(20); m("after_add_20")
      pcall(function() veh:updateTotalMass() end); m("after_updateTotalMass")
      pcall(function() veh:setMass(veh:getMass()) end)
      -- open the container the way a character does (a transfer), then read
      pcall(function() cont:setDrawDirty(true) end)
      m("after_dirty")
      -- put a part in
      local gb = veh:getPartById("GloveBox")
      if gb and gb:getItemContainer() then gb:getItemContainer():AddItem("Base.Axe"); ctx.tick(2); m("glovebox_axe") end
      for _, p in ipairs({"Engine", "Battery"}) do
        local part = veh:getPartById(p)
        if part then local it = part:getInventoryItem(); if it then part:setInventoryItem(nil); ctx.tick(2); m("removed_" .. p) end end
      end
    end
    vremove(veh)
  end
end)

section("V6_lockbroken", function()
  local ids = {"SeatFrontLeft", "SeatFrontRight", "SeatRearLeft", "SeatRearRight"}
  local broken, n = {}, 0
  for rep = 1, 150 do
    local veh = vspawn("Base.CarNormal", (rep % 8) * 10)
    if veh then
      n = n + 1
      local row = {}
      for _, id in ipairs(ids) do
        local part = veh:getPartById(id)
        local d = part and part:getDoor() or nil
        if d then
          local okb, b = pcall(function() return d:isLockBroken() end)
          row[#row + 1] = id .. "=" .. (okb and tostring(b) or "ERR") .. "/" .. tostring(d:isLocked()) .. "/" .. tostring(part:getInventoryItem() ~= nil)
        else row[#row + 1] = id .. "=nodoor" end
      end
      if rep <= 30 or rep % 10 == 0 then ctx.emit({kind = "v6_lock", rep = rep, row = table.concat(row, " ")}) end
      vremove(veh)
    end
  end
end)

section("V7_windshield", function()
  local veh = vspawn("Base.CarNormal", 0)
  if veh then
    local ws = veh:getPartById("Windshield")
    local rows = {}
    for round = 1, 12 do
      ws:setCondition(100)
      pcall(function() ws:getWindow():setDamaged(false) end)
      veh:crash(40, true)
      rows[#rows + 1] = ws:getCondition()
    end
    ctx.emit({kind = "v7_ws_reuse", rows = table.concat(rows, " ")})
    vremove(veh)
  end
  local rows2 = {}
  for rep = 1, 12 do
    local v = vspawn("Base.CarNormal", (rep % 8) * 10)
    if v then
      local ws = v:getPartById("Windshield")
      v:crash(40, true)
      rows2[#rows2 + 1] = ws:getCondition()
      vremove(v)
    end
  end
  ctx.emit({kind = "v7_ws_fresh", rows = table.concat(rows2, " ")})
end)

section("V8_zombie_health", function()
  local function zh(tag)
    local hs = {}
    for i = 1, 30 do
      local ok, zl = pcall(function() return addZombiesInOutfit(px + 10 + (i % 10), py + 20 + math.floor(i / 10), 0, 1, "", 50, false, false, false, false, false, false, 1.0) end)
      if ok and zl and zl:size() > 0 then
        local z = zl:get(0)
        hs[#hs + 1] = string.format("%.3f", z:getHealth())
        pcall(function() z:removeFromWorld(); z:removeFromSquare() end)
      end
    end
    ctx.emit({kind = "v8_health", tag = tag, n = #hs, h = table.concat(hs, " ")})
  end
  for t = 1, 4 do
    opt("ZombieLore.Toughness", t)
    ctx.tick(2)
    zh("tough" .. t)
  end
  opt("ZombieLore.Toughness", 4)
end)

-- V2: start success. The grid of qualities, 300 attempts each, in batches; then the battery charge, tank level and temperature at quality 50.
section("V2_start", function()
  local POLL = 30
  local function batch(specs)
    local group = {}
    for i, c in ipairs(specs) do
      local veh = vspawn("Base.CarNormal", ((i - 1) % 8) * 10)
      if veh then
        local tank = veh:getPartById("GasTank")
        tank:setContainerContentAmount(c.tank or tank:getContainerCapacity())
        veh:getPartById("Engine"):setCondition(c.cond or 100)
        veh:setEngineFeature(c.q, veh:getEngineLoudness(), veh:getEnginePower())
        veh:getPartById("Battery"):getInventoryItem():setUsedDelta(c.bat or 1.0)
        veh:setCurrentKey(veh:createVehicleKey())
        group[#group + 1] = {veh = veh, c = c, seq = {}, last = ""}
      end
    end
    ctx.tick(1)
    for _, g in ipairs(group) do g.veh:tryStartEngine(false) end
    for t = 1, POLL do
      ctx.tick(1)
      for _, g in ipairs(group) do
        local s = tostring(g.veh:getEngineState())
        if s ~= g.last then g.seq[#g.seq + 1] = s .. "@" .. t; g.last = s end
      end
    end
    for _, g in ipairs(group) do
      ctx.emit({kind = "v2_start", q = g.c.q, bat = g.c.bat or 1.0, tank = g.c.tank or -1, temp = g.c.temp or -99, cond = g.c.cond or 100, seq = table.concat(g.seq, ","), final = g.last})
      vremove(g.veh)
    end
  end
  local qs = {1, 2, 3, 4, 5, 6, 8, 10, 12, 15, 20, 25, 30, 40, 50, 60, 70, 80, 90, 95, 98, 99, 100}
  local per_batch = 40
  local queue = {}
  for rep = 1, 120 do for _, q in ipairs(qs) do queue[#queue + 1] = {q = q} end end
  -- shuffle so that a batch mixes qualities
  for i = #queue, 2, -1 do local j = ZombRand(i) + 1; queue[i], queue[j] = queue[j], queue[i] end
  local b = 1
  while b <= #queue do
    local specs = {}
    for i = b, math.min(b + per_batch - 1, #queue) do specs[#specs + 1] = queue[i] end
    batch(specs)
    b = b + per_batch
  end
  -- battery, tank, temperature at quality 50
  local extra = {}
  for rep = 1, 60 do
    for _, bat in ipairs({0.14, 0.2, 0.5, 1.0}) do extra[#extra + 1] = {q = 50, bat = bat} end
    for _, tk in ipairs({1, 5, 20}) do extra[#extra + 1] = {q = 50, tank = tk} end
  end
  b = 1
  while b <= #extra do
    local specs = {}
    for i = b, math.min(b + per_batch - 1, #extra) do specs[#specs + 1] = extra[i] end
    batch(specs)
    b = b + per_batch
  end
  local cm = getClimateManager()
  local temp = cm:getClimateFloat(ClimateManager.FLOAT_TEMPERATURE)
  for _, tv in ipairs({-15, 0, 30}) do
    temp:setEnableAdmin(true); temp:setAdminValue(tv); ctx.tick(10)
    local specs = {}
    for i = 1, 80 do specs[#specs + 1] = {q = 50, temp = tv} end
    batch({unpack(specs, 1, 40)}); batch({unpack(specs, 41, 80)})
  end
  temp:setEnableAdmin(false)
end)
