-- wa4: animals, fourth pass. C1 the body of a dead animal (getters, change over hours); C2 a hutch made by script with hens: eggs in 20 days at 2 updates per game hour; C3 trough names.
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local function addan(kind, x, y, breed) return A.add(cell, kind, x, y, breed) end
local OUTSQ = sites(3, 40, function(sq) return sq:isOutside() and not sq:isInARoom() and sq:getObjects():size() == 1 and sq:isFree(false) end, 40)
local function q(o, m, ...)
  local args = {...}
  local ok, v = pcall(function() return o[m](o, unpack(args)) end)
  if not ok then return "ERR" end
  if type(v) == "number" or type(v) == "boolean" or type(v) == "string" then return v end
  return tostring(v):sub(1, 50)
end

section("C1_body", function()
  local rows = {}
  for i, k in ipairs({"hen", "cow", "ewe"}) do
    local sq = OUTSQ[i]
    local a = addan(k, sq:getX() + 0.5, sq:getY() + 0.5)
    ctx.tick(3)
    a:getData():setAge(500); a:setHoursSurvived(500 * 24)
    local live_w = a:getData():getWeight()
    local meat = a:getMeatRatio()
    a:setHealth(0)
    ctx.tick(3)
    local b = sq:getDeadBody()
    if b then
      if i == 1 then ctx.emit({kind = "c1_methods", v = filt(methods(b), "Rot|Weight|Age|Death|Animal|Item|Corpse|Meat|Fertil|Butcher|Skin|Bone|Hours|Decay|Fresh|Stage|Time")}) end
      local row = {kind = "c1", animal = k, live_weight = live_w, meat_ratio = meat}
      for _, m in ipairs({"getDeathTime", "getRotStage", "getRotTime", "getAge", "getWeight", "getHoursSinceDeath", "getAnimalType", "isAnimal", "getCorpseWeight", "getItemWeight", "getMeatRatio", "getBodyWeight", "isFakeDead", "getOutfitName", "getFullName", "getModData"}) do
        row[m] = q(b, m)
      end
      local ser = {}
      for _, h in ipairs({6, 24, 48, 96}) do
        for s = 1, h do local t = gt:getTimeOfDay() + 1; if t >= 24 then t = t - 24 end; gt:setTimeOfDay(t); ctx.tick(1) end
        ser[#ser + 1] = h .. ":" .. tostring(q(b, "getRotStage")) .. "/" .. tostring(q(b, "getHoursSinceDeath")) .. "/" .. tostring(q(b, "getWeight"))
      end
      row.over_hours = table.concat(ser, " ")
      ctx.emit(row)
    else
      ctx.emit({kind = "c1", animal = k, err = "no body"})
    end
  end
end)

section("C2_hutch", function()
  local def = HutchDefinitions.hutchs["hutchhen"]
  local sq = OUTSQ[10]
  local hutch = IsoHutch.new(sq, true, def.baseSprite, def, nil)
  ctx.emit({kind = "c2_methods", v = filt(methods(hutch), "Egg|Nest|Animal|Hatch|Dirt|Door|Fertil|Capacity|Max|Size")})
  local hens = {}
  for i = 1, 12 do
    local a = addan("hen", sq:getX() + 0.5, sq:getY() + 0.5)
    a:getData():setAge(400); a:setHoursSurvived(400 * 24)
    a:getData():setPreferredHutchPosition(i)
    hutch:addAnimalInside(a)
    hens[#hens + 1] = a
  end
  for i = 1, 2 do
    local a = addan("cockerel", sq:getX() + 0.5, sq:getY() + 0.5)
    a:getData():setAge(400); a:setHoursSurvived(400 * 24)
    a:getData():setPreferredHutchPosition(12 + i)
    hutch:addAnimalInside(a)
  end
  local function eggs()
    local t, tot = {}, 0
    for i = 0, 5 do
      local ok, v = pcall(function() return hutch:getNestBox(i):getEggsNb() end)
      if ok then t[#t + 1] = v; tot = tot + v end
    end
    return table.concat(t, ","), tot
  end
  local function eggitems()
    local c = {}
    for i = 0, 5 do
      pcall(function()
        local box = hutch:getNestBox(i)
        local list = box:getEggs()
        for j = 0, list:size() - 1 do local it = list:get(j); local t = tostring(it:getFullType()); c[t] = (c[t] or 0) + 1 end
      end)
    end
    local ps = {}
    for k, v in pairs(c) do ps[#ps + 1] = k .. "=" .. v end
    return table.concat(ps, " ")
  end
  local e0, t0 = eggs()
  ctx.emit({kind = "c2_start", inside = hutch:getAnimalInside():size(), eggs = e0})
  for day = 1, 20 do
    for h = 1, 24 do
      for _, a in ipairs(hens) do a:getStats():set(CharacterStat.HUNGER, 0); a:getStats():set(CharacterStat.THIRST, 0) end
      A.hours(ctx, 1, 2)
    end
    local e, tot = eggs()
    ctx.emit({kind = "c2_day", day = day, inside = hutch:getAnimalInside():size(), eggs = e, total = tot, items = eggitems(), dirt = hutch:getHutchDirt(), nestdirt = hutch:getNestBoxDirt()})
  end
end)

section("C3_trough_names", function()
  local keys = {}
  for k, v in pairs(_G) do if type(k) == "string" and (string.find(k, "Trough") or string.find(k, "Hutch")) then keys[#keys + 1] = k .. ":" .. type(v) end end
  table.sort(keys)
  ctx.emit({kind = "c3_names", v = table.concat(keys, " ")})
  local sq = OUTSQ[14]
  for _, cn in ipairs({"IsoFeedingTrough", "FeedingTrough"}) do
    local C = _G[cn]
    if C then
      for _, spr in ipairs({"location_farm_accesories_01_4", "location_farm_accesories_01_14"}) do
        local ok, r = pcall(function() return C.new(sq, spr) end)
        ctx.emit({kind = "c3_new", class = cn, sprite = spr, ok = ok, v = tostring(r):sub(1, 80)})
        if ok and r then
          ctx.emit({kind = "c3_methods", v = filt(methods(r), "Feed|Water|Amount|Capacity|Max|Fill|Food|Animal|Type")})
          break
        end
      end
    end
  end
end)
