-- b_probe_a: part B sandbox effects, run 1 (options changed while the server runs; the server is in debug mode so private zombie fields can be read).
-- Sections: O options as the server started; X experience multipliers; R rear vulnerability and the zombie attack on the body; W wound infection factor;
-- Z zombie stats at creation (speed mix, crawl under vehicle, active only, cognition and door opening, fake dead); T clock options; S skeleton share of the
-- time-since-apocalypse option.
-- Written for this project (Track C output of a session that read class E; the private field names used here are not for specs).

-- ---------------------------------------------------------------- O
for _, n in ipairs({"WaterShut", "WaterShutModifier", "ElecShut", "ElecShutModifier", "AlarmDecay", "AlarmDecayModifier", "Alarm", "DayLength", "StartTime",
                    "ZombieLore.ChanceOfAttachedWeapon", "RemoveZombieLoot", "WeaponLootNew", "ZombieLore.Speed", "ZombieLore.SprinterPercentage"}) do
  local ok, v = pcall(function() return optget(n) end)
  ctx.emit({kind = "opt0", name = n, ok = ok, v = tostring(v)})
end

-- ---------------------------------------------------------------- X
do
  local p = newp()
  local xp = p:getXp()
  local perks = {}
  for i = 0, PerkFactory.PerkList:size() - 1 do perks[#perks + 1] = PerkFactory.PerkList:get(i):getType() end
  local function add(pk)
    local before = xp:getXP(pk)
    local ok, err = pcall(function() xp:AddXP(pk, 100, false, true, false) end)
    return ok, xp:getXP(pk) - before, err
  end
  opt("MultiplierConfig.GlobalToggle", false)
  for _, pk in ipairs(perks) do
    local name = tostring(pk)
    local okn, o = pcall(function() return so:getOptionByName("MultiplierConfig." .. name) end)
    if not okn then o = nil end
    for _, m in ipairs({1, 0, 0.5, 3, 10}) do
      if o then o:setValue(m) end
      local ok, d, err = add(pk)
      ctx.emit({kind = "xp", perk = name, hasopt = o ~= nil, toggle = false, m = m, ok = ok, delta = d, err = ok and "" or tostring(err)})
    end
    if o then o:setValue(1) end
    breathe()
  end
  -- the global multiplier with the toggle on: every per-skill option is set to 9 and must be ignored
  opt("MultiplierConfig.GlobalToggle", true)
  for _, name in ipairs({"Cooking", "Axe", "Fitness", "Strength", "Sprinting", "LongBlade", "Woodwork", "Doctor"}) do
    local o = so:getOptionByName("MultiplierConfig." .. name); o:setValue(9)
    for _, g in ipairs({1, 0, 0.5, 2, 7}) do
      opt("MultiplierConfig.Global", g)
      local ok, d, err = add(Perks[name])
      ctx.emit({kind = "xp", perk = name, hasopt = true, toggle = true, m = 9, global = g, ok = ok, delta = d, err = ok and "" or tostring(err)})
    end
    o:setValue(1)
  end
  opt("MultiplierConfig.Global", 1)
  -- a call without the boost flag: the multipliers must not apply
  opt("MultiplierConfig.GlobalToggle", true); opt("MultiplierConfig.Global", 3)
  local before = xp:getXP(Perks.Cooking)
  xp:AddXP(Perks.Cooking, 100, false, false, false)
  ctx.emit({kind = "xp_noboost", global = 3, delta = xp:getXP(Perks.Cooking) - before})
  opt("MultiplierConfig.Global", 1)
end

-- ---------------------------------------------------------------- R
do
  local p = newp()
  local bd = p:getBodyDamage()
  local z = IsoZombie.new(getCell())
  z:setZ(0)
  local function place(dx, dy)
    z:setX(p:getX() + dx); z:setY(p:getY() + dy)
  end
  local function face(dx, dy)
    local ok = pcall(function() local fd = p:getForwardDirection(); fd:set(dx, dy); p:setForwardDirection(fd) end)
    if not ok then pcall(function() p:setForwardDirection(Vector2.new(dx, dy)) end) end
  end
  local function kind(bp)
    if bp:bitten() then return "bite" end
    if bp:isCut() then return "cut" end
    if bp:scratched() then return "scratch" end
    return "none"
  end
  local function series(tag, N)
    local cnt = {}
    local bp = bd:getBodyPart(BodyPartType.Torso_Upper)
    for i = 1, N do
      if i % 20 == 0 then breathe() end
      bd:RestoreToFullHealth()
      bd:AddRandomDamageFromZombie(z, "", 6)
      local k = kind(bp)
      cnt[k] = (cnt[k] or 0) + 1
    end
    local side = "?"
    pcall(function() side = tostring(p:testDotSide(z)) end)
    ctx.emit({kind = "rear", tag = tag, side = side, rear = optget("RearVulnerability"), N = N, count = cnt, melee = p:getMeleeCombatMod()})
  end
  for _, rv in ipairs({3, 1, 2}) do
    opt("RearVulnerability", rv)
    place(2, 0); face(1, 0);  series("front", 800)    -- zombie in front
    place(2, 0); face(-1, 0); series("behind", 800)   -- zombie behind
    place(2, 0); face(0, -1); series("side", 800)     -- zombie to the side
  end
  opt("RearVulnerability", 3)
  -- the Strength option's drag-down requirement is not reachable from a script (it needs attackers standing around the target)
end

-- ---------------------------------------------------------------- W
do
  local p = newp()
  local bd = p:getBodyDamage()
  local a = bd:getBodyPart(BodyPartType.Hand_L)
  local b = bd:getBodyPart(BodyPartType.Torso_Upper)
  local ok1 = pcall(function() a:setInfectedWound(true); a:setWoundInfectionLevel(0.5) end)
  local ok2 = pcall(function() b:setInfectedWound(true); b:setWoundInfectionLevel(0.8) end)
  ctx.emit({kind = "woundsetup", ok1 = ok1, ok2 = ok2, a = a:getWoundInfectionLevel(), b = b:getWoundInfectionLevel(), infA = a:isInfectedWound(), infB = b:isInfectedWound()})
  for _, f in ipairs({1, 0, 0.5, 5, 10, 0.1}) do
    opt("WoundInfectionFactor", f)
    ctx.emit({kind = "woundlevel", factor = f, level = bd:getGeneralWoundInfectionLevel()})
  end
  opt("WoundInfectionFactor", 1)
end

-- ---------------------------------------------------------------- Z
local function spawn_one(fake, crawler)
  local x, y = math.floor(bot:getX()) + 6, math.floor(bot:getY())
  local list = addZombiesInOutfit(x, y, 0, 1, "Generic01", 0, crawler or false, false, fake or false, false, false, false, 1.0)
  local z = list and list:get(0)
  return z
end
local function remove(z) pcall(function() z:removeFromWorld(); z:removeFromSquare() end) end
local function stats(z)
  return {speed = z:getSpeedType(), walk = tostring(z:getWalkType()), health = z:getHealth(),
          strength = num(fieldOf(z, "strength")), cognition = num(fieldOf(z, "cognition")), memory = num(fieldOf(z, "memory")),
          sight = num(fieldOf(z, "sight")), hearing = num(fieldOf(z, "hearing")), inactive = tostring(fieldOf(z, "inactive")),
          crawlveh = tostring(fieldOf(z, "canCrawlUnderVehicle"))}
end
local function tally(t, key) t[key] = (t[key] or 0) + 1 end

-- Z1 speed mix: Speed 4 with the sprinter percentage 0, 30, 60, 100; Speed 1, 2, 3
opt("ZombieLore.ActiveOnly", 1)
for _, cfg in ipairs({{4, 0, 200}, {4, 30, 300}, {4, 60, 300}, {4, 100, 100}, {1, 0, 40}, {2, 0, 40}, {3, 0, 40}}) do
  opt("ZombieLore.Speed", cfg[1]); opt("ZombieLore.SprinterPercentage", cfg[2])
  local byspeed, bywalk = {}, {}
  for i = 1, cfg[3] do
    local z = spawn_one()
    if z then local s = stats(z); tally(byspeed, tostring(s.speed)); tally(bywalk, s.walk:gsub("%d", "#")); remove(z) end
    breathe()
  end
  ctx.emit({kind = "speedmix", speed = cfg[1], sprinter_pct = cfg[2], n = cfg[3], byspeed = byspeed, bywalk = bywalk})
end
opt("ZombieLore.Speed", 4); opt("ZombieLore.SprinterPercentage", 0)

-- Z2 crawl under vehicle, values 1 to 7
for v = 1, 7 do
  opt("ZombieLore.CrawlUnderVehicle", v)
  local c = {}
  for i = 1, 150 do
    local z = spawn_one()
    if z then tally(c, stats(z).crawlveh); remove(z) end
    breathe()
  end
  ctx.emit({kind = "crawlveh", option = v, n = 150, counts = c})
end
opt("ZombieLore.CrawlUnderVehicle", 5)

-- Z3 active only (the clock is in the morning at the start): value 1 both, 2 night only, 3 day only; with Speed 4 and 50 percent sprinters
opt("ZombieLore.Speed", 4); opt("ZombieLore.SprinterPercentage", 50)
local function try_call(f) local ok, v = pcall(f) if ok then return v end return "n/a" end
for v = 1, 3 do
  opt("ZombieLore.ActiveOnly", v)
  local inact, speed, mem = {}, {}, {}
  for i = 1, 60 do
    local z = spawn_one()
    if z then local s = stats(z); tally(inact, s.inactive); tally(speed, tostring(s.speed)); tally(mem, tostring(s.memory)); remove(z) end
    breathe()
  end
  ctx.emit({kind = "activeonly", option = v, tod = gt:getTimeOfDay(), isDay = try_call(function() return gt:isDay() end),
            isNight = try_call(function() return gt:isNight() end), n = 60, inactive = inact, speed = speed, memory = mem})
end
opt("ZombieLore.ActiveOnly", 1); opt("ZombieLore.Speed", 4); opt("ZombieLore.SprinterPercentage", 0)

-- Z4 cognition 4 with the door-opening percentage 20 and 100; options 1, 2, 3
for _, cfg in ipairs({{1, 0}, {2, 0}, {3, 0}, {4, 20}, {4, 100}}) do
  opt("ZombieLore.Cognition", cfg[1]); opt("ZombieLore.DoorOpeningPercentage", cfg[2])
  local c = {}
  for i = 1, 100 do
    local z = spawn_one()
    if z then tally(c, tostring(stats(z).cognition)); remove(z) end
    breathe()
  end
  ctx.emit({kind = "cognition", option = cfg[1], door_pct = cfg[2], n = 100, counts = c})
end
opt("ZombieLore.Cognition", 3); opt("ZombieLore.DoorOpeningPercentage", 0)

-- Z5 fake dead
for v = 1, 3 do
  opt("ZombieLore.DisableFakeDead", v)
  local c = {}
  for i = 1, 40 do
    local z = spawn_one(true, false)
    if z then tally(c, tostring(z:isFakeDead())); remove(z) end
    breathe()
  end
  ctx.emit({kind = "fakedead", option = v, n = 40, counts = c})
end
opt("ZombieLore.DisableFakeDead", 1)

-- ---------------------------------------------------------------- T
do
  local function climate()
    local out = {}
    for _, f in ipairs({"getDayLightStrength", "getNightStrength", "getAmbient", "getSeasonName"}) do
      out[f] = try_call(function() return getClimateManager()[f](getClimateManager()) end)
    end
    local s = try_call(function() return getClimateManager():getSeason() end)
    if s ~= "n/a" then
      for _, f in ipairs({"getDawn", "getDusk", "getDayHighNoon", "getDaylight"}) do
        out[f] = try_call(function() return s[f](s) end)
      end
    end
    return out
  end
  for _, v in ipairs({1, 2, 3}) do
    opt("DayNightCycle", v)
    ctx.tick(2)
    ctx.emit({kind = "daynight", option = v, tod = gt:getTimeOfDay(), isDay = try_call(function() return gt:isDay() end), isNight = try_call(function() return gt:isNight() end), climate = climate()})
  end
  opt("DayNightCycle", 1)
  for _, v in ipairs({1, 3, 5}) do
    opt("NightLength", v)
    ctx.tick(2)
    ctx.emit({kind = "nightlength", option = v, tod = gt:getTimeOfDay(), climate = climate()})
  end
  opt("NightLength", 3)
end

-- ---------------------------------------------------------------- S
do
  local x, y = math.floor(bot:getX()) + 8, math.floor(bot:getY())
  local sq = getCell():getGridSquare(x, y, 0)
  for _, v in ipairs({1, 7, 13}) do
    opt("TimeSinceApo", v)
    local c = {}
    for i = 1, 200 do
      local ok, body = pcall(function() return sq:addCorpse() end)
      if ok and body then tally(c, tostring(body:isSkeleton())); pcall(function() body:removeFromWorld(); body:removeFromSquare() end) else tally(c, "err") end
      breathe()
    end
    ctx.emit({kind = "skeleton", option = v, n = 200, counts = c})
  end
  opt("TimeSinceApo", 1)
end
