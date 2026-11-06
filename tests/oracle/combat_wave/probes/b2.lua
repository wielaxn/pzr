-- Combat wave batch 2 (spec writer, oracle only): swing speed, zombie hearing multipliers, toughness against Hit, client Lua loading, room panic.
-- Run: python3 tools/oracle/sim.py --bot --script tests/oracle/combat_wave/probes/b2.lua --id combatw_b2 --port 27651
local ctx = ...
local bot = ctx.player()
local function try(label, fn)
  local ok, v = pcall(fn)
  if not ok then ctx.emit({label = label, ok = false, err = tostring(v)}) end
  return ok, v
end
local function row(t) ctx.emit(t) end
local cell = getCell()
local P = IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), bot:getX() + 1, bot:getY() + 1, 0)

-- S1 swing speed: 200 reads per state
local MELEE = {"Axe","Blunt","SmallBlunt","LongBlade","SmallBlade","Spear"}
local function stats1(item, tag)
  local lo, hi, sum = 1e9, -1e9, 0
  local n = 200
  for i = 1, n do
    local v = P:calculateCombatSpeed()
    if v < lo then lo = v end
    if v > hi then hi = v end
    sum = sum + v
  end
  row({s = "speed", tag = tag, lo = lo, hi = hi, mean = sum / n, weapon = item and item:getFullType() or "none"})
end
try("S1", function()
  for _, w in ipairs({"Base.BaseballBat","Base.Axe","Base.KitchenKnife","Base.Machete","Base.Sledgehammer","Base.Pistol","Base.Shotgun","Base.Crowbar"}) do
    local item = instanceItem(w)
    P:setPrimaryHandItem(item) P:setSecondaryHandItem(item:isTwoHandWeapon() and item or nil)
    for _, sk in ipairs({0, 5, 10}) do
      for _, k in ipairs(MELEE) do P:setPerkLevelDebug(Perks[k], sk) end
      P:setPerkLevelDebug(Perks.Fitness, sk) P:setPerkLevelDebug(Perks.Aiming, sk)
      P:update() P:update()
      stats1(item, "skill" .. sk)
    end
    for _, k in ipairs(MELEE) do P:setPerkLevelDebug(Perks[k], 0) end
    P:setPerkLevelDebug(Perks.Fitness, 0) P:setPerkLevelDebug(Perks.Aiming, 0)
    P:setPerkLevelDebug(Perks.Strength, 5)
    P:update() P:update()
    stats1(item, "base")
    if item:isTwoHandWeapon() then P:setSecondaryHandItem(nil) stats1(item, "onehand") P:setSecondaryHandItem(item) end
    for _, e in ipairs({0.7, 0.4, 0.2, 0.05}) do
      P:getStats():set(CharacterStat.ENDURANCE, e) P:update() P:update()
      stats1(item, "endurance" .. e)
    end
    P:getStats():set(CharacterStat.ENDURANCE, 1) P:update() P:update()
    for _, st in ipairs({{"PANIC", 40}, {"PANIC", 90}, {"STRESS", 0.6}, {"STRESS", 1.0}, {"FATIGUE", 0.9}}) do
      P:getStats():set(CharacterStat[st[1]], st[2]) P:update() P:update()
      stats1(item, st[1] .. st[2])
      P:getStats():set(CharacterStat[st[1]], 0) P:update() P:update()
    end
    for _, st in ipairs({3, 6}) do
      local bp = P:getBodyDamage():getBodyPart(BodyPartType.Hand_R)
      bp:setAdditionalPain(st * 10) P:update() P:update()
      stats1(item, "armpain" .. st * 10)
      bp:setAdditionalPain(0) P:update() P:update()
    end
  end
end)

-- S2 hearing and vision multipliers of a zombie: worn items, weather
local function zombie() local z = IsoZombie.new(cell) z:setX(bot:getX() + 3) z:setY(bot:getY()) z:setZ(0) return z end
try("S2", function()
  local function g(z, n) local ok, v = pcall(function() return z[n](z) end) return ok and v or ("E:" .. tostring(v)) end
  local z0 = zombie()
  row({s = "hear", tag = "bare", hear = g(z0, "getWornItemsHearingMultiplier"), vis = g(z0, "getWornItemsVisionMultiplier"), weather = g(z0, "getWeatherHearingMultiplier")})
  local sets = {{"Base.Hat_EarMuff_Protectors"}, {"Base.Hat_BaseballHelmet"}, {"Base.Hat_HeadSack_Burlap"}, {"Base.Hat_EarMuff_Protectors","Base.Hat_BaseballHelmet"},
                {"Base.Glasses_Eyepatch_Left"}, {"Base.Glasses_Eyepatch_Left","Base.Glasses_Eyepatch_Right"}, {"Base.Glasses_MonocleLeft"}, {"Base.Hat_Spiffo"},
                {"Base.Glasses_Novelty_Xray"}, {"Base.Hat_HeadSack_Burlap","Base.Glasses_OldWeldingGoggles"}}
  local function worldZombie()
    local zl = addZombiesInOutfit(bot:getX() + 4, bot:getY() + 4, 0, 1, "", 50, false, false, false, false, false, false, 1.0)
    if zl and zl:size() > 0 then local z = zl:get(0) z:clearWornItems() return z, true end
    return zombie(), false
  end
  for _, s in ipairs(sets) do
    local z, inworld = worldZombie()
    local worn = {}
    for _, f in ipairs(s) do
      local okw, err = pcall(function() local it = instanceItem(f) z:getInventory():AddItem(it) z:setWornItem(it:getBodyLocation(), it) end)
      worn[#worn + 1] = f .. (okw and "" or ("!" .. tostring(err)))
    end
    row({s = "hear", tag = table.concat(worn, "+"), inworld = inworld, using = g(z, "isUsingWornItems"), n = z:getWornItems():size(), hear = g(z, "getWornItemsHearingMultiplier"), vis = g(z, "getWornItemsVisionMultiplier")})
    if inworld then pcall(function() z:removeFromWorld() z:removeFromSquare() end) end
  end
  local cm = getClimateManager()
  local ids = {}
  for i = 0, cm:getFloatMax() - 1 do ids[cm:getClimateFloat(i):getName()] = i end
  local function force(name, v) local f = cm:getClimateFloat(ids[name]) f:setEnableAdmin(true) f:setAdminValue(v) end
  local gt = getGameTime()
  local k = 0
  local function settle() k = k + 1 gt:setTimeOfDay(1.0 + ((k * 7) % 1200) / 60.0) gt:update(false) cm:update() end
  cm:resetOverrides() cm:resetAdmin() cm:resetModded()
  for _, cfg in ipairs({{}, {PRECIPITATION_INTENSITY = 0.25}, {PRECIPITATION_INTENSITY = 0.5}, {PRECIPITATION_INTENSITY = 1.0}, {FOG_INTENSITY = 0.5}, {FOG_INTENSITY = 1.0},
                        {WIND_INTENSITY = 0.5}, {WIND_INTENSITY = 1.0}, {PRECIPITATION_INTENSITY = 1.0, WIND_INTENSITY = 1.0, FOG_INTENSITY = 1.0}}) do
    cm:resetOverrides() cm:resetAdmin() cm:resetModded()
    local tag = {}
    for name, v in pairs(cfg) do force(name, v) tag[#tag + 1] = name .. "=" .. v end
    settle()
    local z = zombie()
    row({s = "weather", tag = table.concat(tag, ","), weather = g(z, "getWeatherHearingMultiplier"), hear = g(z, "getWornItemsHearingMultiplier")})
  end
  cm:resetOverrides() cm:resetAdmin() cm:resetModded()
end)

-- S3 toughness option against Hit and against the health a zombie starts with
try("S3", function()
  local bat = instanceItem("Base.BaseballBat")
  P:setPrimaryHandItem(bat) P:setSecondaryHandItem(bat)
  for _, t in ipairs({1, 2, 3, 4}) do
    getSandboxOptions():getOptionByName("ZombieLore.Toughness"):setValue(t)
    for i = 1, 3 do
      local z = zombie()
      local h0 = z:getHealth()
      z:setForwardDirection(Vector2.new(-1, 0))
      z:setHealth(100)
      local r = z:Hit(bat, P, 1.0, false, 1.0, false)
      row({s = "tough", t = t, startHealth = h0, ret = r, dh = 100 - z:getHealth()})
    end
  end
  getSandboxOptions():getOptionByName("ZombieLore.Toughness"):setValue(4)
end)

-- S4 can client Lua be loaded here
try("S4", function()
  local function t(label, fn) local ok, v = pcall(fn) row({s = "clientlua", label = label, ok = ok, v = tostring(v):sub(1, 160)}) end
  t("require ISBaseTimedAction", function() return require("TimedActions/ISBaseTimedAction") end)
  t("require ISUI/ISPanel", function() return require("ISUI/ISPanel") end)
  t("ISBaseTimedAction global", function() return type(ISBaseTimedAction) end)
  t("ISPanel global", function() return type(ISPanel) end)
  t("ISInventoryPane global", function() return type(ISInventoryPane) end)
  t("getFileReader media path", function() return tostring(getFileReader("media/lua/client/TimedActions/ISBaseTimedAction.lua", false)) end)
  t("getModFileReader", function() return tostring(getModFileReader("pzr_oracle", "media/lua/client/x.lua", false)) end)
  t("loadfile", function() return tostring(loadfile) end)
  t("dofile", function() return tostring(dofile) end)
  t("getLuaFile", function() return tostring(getLuaFileExists and getLuaFileExists("client/TimedActions/ISBaseTimedAction.lua")) end)
  t("reloadLuaFile", function() return tostring(reloadLuaFile) end)
end)

-- S7 can the attack code of a player run here: a world zombie in front, events logged
try("S7", function()
  local LOG = {}
  for _, n in ipairs({"OnWeaponSwing","OnWeaponHitCharacter","OnHitZombie","OnWeaponSwingHitPoint","OnPlayerAttackFinished","OnWeaponHitXp","OnZombieDead"}) do
    pcall(function() Events[n].Add(function(...) LOG[#LOG + 1] = n end) end)
  end
  local bat = instanceItem("Base.BaseballBat")
  local A = IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), bot:getX() + 2.5, bot:getY() + 2.5, 0)
  A:setPrimaryHandItem(bat) A:setSecondaryHandItem(bat)
  local zl = addZombiesInOutfit(A:getX() + 1.0, A:getY(), 0, 1, "", 50, false, false, false, false, false, false, 1.0)
  row({s = "attack", step = "spawn", size = zl and zl:size() or -1})
  local z = zl:get(0)
  z:setHealth(100)
  row({s = "attack", step = "setup", zx = z:getX(), zy = z:getY(), ax = A:getX(), ay = A:getY(), world = getCell():getZombieList():size()})
  A:setForwardDirection(Vector2.new(1, 0))
  local function report(tag) row({s = "attack", step = tag, events = table.concat(LOG, ","), zh = z:getHealth(), endurance = A:getStats():get(CharacterStat.ENDURANCE), cond = bat:getCondition()}) LOG = {} end
  for _, call in ipairs({
    {"AttemptAttack1", function() return A:AttemptAttack(1.0) end},
    {"AttemptAttack0", function() return A:AttemptAttack(0.0) end},
    {"DoAttack", function() return A:DoAttack(1.0) end},
    {"setDoShove", function() A:setDoShove(true) A:update() return "" end},
    {"pressedAttack", function() A:pressedAttack() return "" end},
    {"setAttackStarted", function() A:setAttackStarted(true) A:update() return "" end},
    {"update5", function() for i = 1, 5 do A:update() end return "" end},
    {"SwipeInstance", function() return tostring(SwipeStatePlayer.instance()) end},
    {"WeaponHit", function() return tostring(A:WeaponHit(z, bat, 1.0)) end},
    {"getAttackVars", function() local v = A:getAttackVars() return tostring(v) end},
  }) do
    local ok, v = pcall(call[2])
    row({s = "attack", step = call[1], ok = ok, v = tostring(v):sub(1, 120)})
    report(call[1])
  end
end)
ctx.emit({s = "b2_done"})
