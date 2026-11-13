-- c_probe_b: sandbox effects, part C, run 2 (after wlib.lua): compost time on a composter made by script, fuel pump made from a tile that has a fuel amount.
local function optv(name, v) so:getOptionByName(name):setValue(v); so:toLua() end
local function pc(f) local ok, v = pcall(f) if ok then return v end return "ERR:" .. tostring(v) end
local G = sites(2, 30, function(s) return s:isOutside() and not s:isInARoom() and s:isFree(false) and s:getObjects():size() <= 1 end, 20)
ctx.emit({kind = "b_sites", n = #G})
section("C1_compost", function()
  local sq = G[1]
  local comp = IsoCompost.new(cell, sq, getSprite("camping_01_19"))
  sq:AddSpecialObject(comp)
  ctx.tick(3)
  ctx.emit({kind = "c1_made", ok = comp ~= nil, container = pc(function() return comp:getContainer():getType() end)})
  local hoursOf = {168, 336, 504, 672, 1008, 1344, 1680, 2016}
  for v = 1, 8 do
    optv("CompostTime", v)
    comp:setCompost(0)
    local c = comp:getContainer()
    c:clear()
    local age = 100
    setclock(age); ctx.tick(3)
    local f = instanceItem("Base.Apple")
    pcall(function() f:setAge(f:getOffAgeMax() + 100) end)
    c:AddItem(f)
    ctx.tick(2)
    local rows = {}
    local h = hoursOf[v]
    for _, step in ipairs({h - 24, 12, 24}) do
      age = age + step
      setclock(age)
      ctx.tick(3)
      rows[#rows + 1] = string.format("age+%d:items%d:ctime%.1f:compost%.1f", step, c:getItems():size(), pc(function() return f:getCompostTime() end), comp:getCompost())
    end
    ctx.emit({kind = "c1", option = v, expect_hours = pc(function() return so:getCompostHours() end), rows = table.concat(rows, " | ")})
  end
  optv("CompostTime", 2)
  setclock(10)
end)
section("P1_pump", function()
  local found
  for _, prefix in ipairs({"location_shop_gas2go_01_", "location_shop_fossoil_01_", "fixtures_pump_01_", "industry_gas_01_", "location_shop_generic_01_", "street_trafficlights_01_"}) do
    for i = 0, 40 do
      if not found then
        local name = prefix .. i
        local ok, has = pcall(function() local sp = getSprite(name); return sp and sp:getProperties():Is("fuelAmount") end)
        if ok and has then found = name end
      end
    end
  end
  ctx.emit({kind = "p1_sprite", name = tostring(found)})
  if found then
    local sq = G[2]
    local obj = IsoObject.new(cell, sq, getSprite(found))
    sq:AddTileObject(obj)
    ctx.tick(3)
    setclock(10)
    ctx.emit({kind = "p1_made", sprite_max = pc(function() return obj:getSprite():getProperties():Val("fuelAmount") end), grid = pc(function() return obj:hasGridPower() end),
      moddata = pc(function() local t = {} for k, v in pairs(obj:getModData()) do t[#t + 1] = tostring(k) .. "=" .. tostring(v) end return table.concat(t, ",") end),
      first_read = pc(function() return obj:getPipedFuelAmount() end)})
    local cfgs = {
      {name = "default", inf = false, mn = 0, mx = 0.8, empty = 20},
      {name = "infinite", inf = true, mn = 0, mx = 0.8, empty = 20},
      {name = "min.5max.5", inf = false, mn = 0.5, mx = 0.5, empty = 0},
      {name = "min.9max.2", inf = false, mn = 0.9, mx = 0.2, empty = 0},
      {name = "empty100", inf = false, mn = 0, mx = 1, empty = 100},
      {name = "full", inf = false, mn = 1, mx = 1, empty = 0},
    }
    for _, c in ipairs(cfgs) do
      optv("FuelStationGasInfinite", c.inf); optv("FuelStationGasMin", c.mn); optv("FuelStationGasMax", c.mx); optv("FuelStationGasEmptyChance", c.empty)
      local vals = {}
      for i = 1, 60 do
        obj:getModData().fuelAmount = nil
        vals[#vals + 1] = pc(function() return obj:getPipedFuelAmount() end)
      end
      ctx.emit({kind = "p1", cfg = c.name, vals = table.concat(vals, " ")})
    end
    optv("FuelStationGasInfinite", false); optv("FuelStationGasMin", 0); optv("FuelStationGasMax", 0.8); optv("FuelStationGasEmptyChance", 20)
    setclock(5000)
    obj:getModData().fuelAmount = nil
    ctx.emit({kind = "p1_gridoff", read = pc(function() return obj:getPipedFuelAmount() end), moddata_after = tostring(obj:getModData().fuelAmount)})
    setclock(10)
  end
end)
