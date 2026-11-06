-- wv2: engine start success against the air temperature (forced through the climate manager), at engine quality 50 and 100; and the windshield that ignores damage once broken.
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
local cm = getClimateManager()
local temp = cm:getClimateFloat(ClimateManager.FLOAT_TEMPERATURE)
local POLL = 30
local function batch(specs)
  local group = {}
  for i, c in ipairs(specs) do
    local veh = vspawn("Base.CarNormal", ((i - 1) % 8) * 10)
    if veh then
      local tank = veh:getPartById("GasTank")
      tank:setContainerContentAmount(tank:getContainerCapacity())
      veh:getPartById("Engine"):setCondition(100)
      veh:setEngineFeature(c.q, veh:getEngineLoudness(), veh:getEnginePower())
      veh:getPartById("Battery"):getInventoryItem():setUsedDelta(1.0)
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
    ctx.emit({kind = "v2c_start", q = g.c.q, temp = g.c.temp, seq = table.concat(g.seq, ","), final = g.last})
    vremove(g.veh)
  end
end
for _, tv in ipairs({-20, -10, 0, 10, 20, 30, 40}) do
  temp:setEnableAdmin(true); temp:setAdminValue(tv); ctx.tick(10)
  local rd = -99
  pcall(function() rd = cm:getTemperature() end)
  ctx.emit({kind = "v2c_temp", set = tv, read = rd})
  for _, q in ipairs({50, 100}) do
    for rep = 1, 4 do
      local specs = {}
      for i = 1, 40 do specs[#specs + 1] = {q = q, temp = tv} end
      batch(specs)
    end
  end
end
temp:setEnableAdmin(false)
-- the windshield: damage, condition reset with and without clearing the window's own broken state
do
  local veh = vspawn("Base.CarNormal", 0)
  if veh then
    local ws = veh:getPartById("Windshield")
    local win = ws:getWindow()
    local rows = {}
    for round = 1, 8 do
      ws:setCondition(100)
      local broken0 = "?"
      pcall(function() broken0 = tostring(win:isDamaged()) end)
      veh:crash(40, true)
      rows[#rows + 1] = round .. ":" .. broken0 .. ">" .. ws:getCondition()
    end
    ctx.emit({kind = "v7b_no_reset", rows = table.concat(rows, " ")})
    vremove(veh)
  end
end
