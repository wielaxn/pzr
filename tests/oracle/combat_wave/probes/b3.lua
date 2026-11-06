-- Combat wave batch 3 (spec writer, oracle only): world zombies (worn-item multipliers, stats by option, the attack code), rooms and phobia panic, nutrition weight.
-- Run: python3 tools/oracle/sim.py --bot --script tests/oracle/combat_wave/probes/b3.lua --id combatw_b3 --port 27652
local ctx = ...
local bot = ctx.player()
local cell = getCell()
local function row(t) ctx.emit(t) end
local function try(label, fn)
  local ok, v = pcall(fn)
  if not ok then row({label = label, ok = false, err = tostring(v)}) end
  return ok, v
end
local function g(o, n, ...) local a = {...} local ok, v = pcall(function() return o[n](o, unpack(a)) end) if ok then return v end return "E:" .. tostring(v):sub(1, 60) end
local cx, cy = math.floor(bot:getX()), math.floor(bot:getY())

local function freeSquare(outside)
  for r = 1, 30 do
    for dx = -r, r do
      for dy = -r, r do
        if math.max(math.abs(dx), math.abs(dy)) == r then
          local sq = cell:getGridSquare(cx + dx, cy + dy, 0)
          if sq and sq:isFree(false) and ((outside and sq:isOutside() and not sq:isInARoom()) or (not outside and sq:isInARoom())) then return sq end
        end
      end
    end
  end
end

local out = freeSquare(true)
row({s = "spot", x = out:getX(), y = out:getY()})

local function worldZombie()
  local zl = addZombiesInOutfit(out:getX() + 0.5, out:getY() + 0.5, 0, 1, "", 50, false, false, false, false, false, false, 1.0)
  if zl and zl:size() > 0 then return zl:get(0) end
  return nil
end
local function drop(z) pcall(function() z:removeFromWorld() z:removeFromSquare() end) end

try("T1", function()
  local z = worldZombie()
  row({s = "t1", spawned = z ~= nil, world = cell:getZombieList():size()})
  if not z then return end
  row({s = "t1", using = g(z, "isUsingWornItems"), worn = z:getWornItems():size(), hear = g(z, "getWornItemsHearingMultiplier"), vis = g(z, "getWornItemsVisionMultiplier")})
  z:clearWornItems()
  local sets = {{}, {"Base.Hat_EarMuff_Protectors"}, {"Base.Hat_BaseballHelmet"}, {"Base.Hat_HeadSack_Burlap"}, {"Base.Hat_EarMuff_Protectors", "Base.Hat_BaseballHelmet"},
                {"Base.Glasses_Eyepatch_Left"}, {"Base.Glasses_Eyepatch_Left", "Base.Glasses_Eyepatch_Right"}, {"Base.Glasses_MonocleLeft"}, {"Base.Hat_Spiffo"},
                {"Base.Glasses_Novelty_Xray"}, {"Base.Hat_HeadSack_Burlap", "Base.Glasses_OldWeldingGoggles"}, {"Base.Hat_Army"}, {"Base.Hat_BikerHelmet"}}
  for _, s in ipairs(sets) do
    z:clearWornItems()
    for _, f in ipairs(s) do pcall(function() local it = instanceItem(f) z:getInventory():AddItem(it) z:setWornItem(it:getBodyLocation(), it) end) end
    row({s = "t1worn", tag = table.concat(s, "+"), using = g(z, "isUsingWornItems"), n = z:getWornItems():size(), hear = g(z, "getWornItemsHearingMultiplier"), vis = g(z, "getWornItemsVisionMultiplier")})
  end
  drop(z)
end)

-- T3 zombie stats by option (DoZombieStats on a made zombie)
try("T3", function()
  for _, t in ipairs({1, 2, 3, 4}) do
    local opt = getSandboxOptions():getOptionByName("ZombieLore.Toughness")
    row({s = "t3opt", exists = opt ~= nil})
    if opt then opt:setValue(t) end
    for i = 1, 4 do
      local z = IsoZombie.new(cell)
      pcall(function() z:DoZombieStats() end)
      row({s = "t3", t = t, health = z:getHealth(), speed = g(z, "getSpeedType")})
    end
  end
  getSandboxOptions():getOptionByName("ZombieLore.Toughness"):setValue(4)
end)

-- T4 the attack code of a player against a world zombie in front of it
try("T4", function()
  local LOG = {}
  for _, n in ipairs({"OnWeaponSwing","OnWeaponHitCharacter","OnHitZombie","OnWeaponSwingHitPoint","OnPlayerAttackFinished","OnWeaponHitXp","OnZombieDead"}) do
    pcall(function() Events[n].Add(function(...) LOG[#LOG + 1] = n end) end)
  end
  local bat = instanceItem("Base.BaseballBat")
  local A = IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), out:getX() - 1.0 + 0.5, out:getY() + 0.5, 0)
  A:setPrimaryHandItem(bat) A:setSecondaryHandItem(bat)
  local z = worldZombie()
  if not z then row({s = "t4", note = "no zombie"}) return end
  z:setHealth(100)
  A:setForwardDirection(Vector2.new(1, 0))
  local function report(tag) row({s = "t4", step = tag, events = table.concat(LOG, ","), zh = z:getHealth(), endurance = A:getStats():get(CharacterStat.ENDURANCE), cond = bat:getCondition(), dist = A:DistTo(z)}) LOG = {} end
  for _, c in ipairs({
    {"AttemptAttack1", function() return A:AttemptAttack(1.0) end},
    {"DoAttack", function() return A:DoAttack(1.0) end},
    {"setDoShove", function() A:setDoShove(true) A:update() return "" end},
    {"pressedAttack", function() A:pressedAttack() return "" end},
    {"setAttackStarted", function() A:setAttackStarted(true) A:update() return "" end},
    {"update5", function() for i = 1, 5 do A:update() end return "" end},
    {"SwipeInstance", function() return tostring(SwipeStatePlayer.instance()) end},
    {"WeaponHit", function() return tostring(A:WeaponHit(z, bat, 1.0)) end},
    {"getAttackVars", function() return tostring(A:getAttackVars()) end},
  }) do
    local ok, v = pcall(c[2])
    row({s = "t4", step = c[1], ok = ok, v = tostring(v):sub(1, 120)})
    report(c[1])
  end
  drop(z)
end)

-- T5 panic of a claustrophobic character in different rooms
try("T5", function()
  local rooms, seen = {}, {}
  for dx = -45, 45 do
    for dy = -45, 45 do
      local sq = cell:getGridSquare(cx + dx, cy + dy, 0)
      if sq and sq:isInARoom() and sq:isFree(false) then
        local room = sq:getRoom()
        local key = tostring(room)
        if not seen[key] then
          seen[key] = true
          rooms[#rooms + 1] = {sq = sq, room = room}
        end
      end
    end
  end
  row({s = "t5n", rooms = #rooms})
  local trait = CharacterTrait.CLAUSTROPHOBIC
  local n = 0
  for _, r in ipairs(rooms) do
    n = n + 1
    if n > 60 then break end
    local P = IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), r.sq:getX() + 0.5, r.sq:getY() + 0.5, 0)
    P:getCharacterTraits():add(trait)
    local gt = getGameTime()
    gt:setMultiplier(gt:getMultiplier())
    P:update()
    local size = g(r.room:getSquares(), "size")
    row({s = "t5", size = size, name = g(r.room, "getName"), panic = P:getStats():get(CharacterStat.PANIC), x = r.sq:getX(), y = r.sq:getY(),
         light = g(r.sq, "getLightLevel", 0), mult = gt:getMultiplier()})
  end
end)

-- T6 nutrition weight by start value
try("T6", function()
  local P = IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), out:getX() + 0.5, out:getY() + 0.5, 0)
  local nu = P:getNutrition()
  for _, w in ipairs({35, 50, 60, 70, 74, 74.9, 75, 75.1, 80, 90, 100, 120}) do
    nu:setWeight(w)
    local w0 = nu:getWeight()
    local cal0, prot0, carb0, lip0 = nu:getCalories(), nu:getProteins(), nu:getCarbohydrates(), nu:getLipids()
    P:update()
    local w1 = nu:getWeight()
    for i = 1, 19 do P:update() end
    local w20 = nu:getWeight()
    row({s = "t6", w = w, w0 = w0, w1 = w1, w20 = w20, cal0 = cal0, cal20 = nu:getCalories(), prot = nu:getProteins() - prot0, carb = nu:getCarbohydrates() - carb0, lip = nu:getLipids() - lip0,
         inc = g(nu, "isIncWeight"), dec = g(nu, "isDecWeight"), mult = getGameTime():getMultiplier()})
  end
end)
row({s = "b3_done"})
