-- ZC-RUN-3 (stock client, solo world; harness author; spec sim/zombie-catalogue.md ZC17, ZC19, ZC20, ZC21, ZC27). Parts, each with its own tag family:
--   fk_d<d>_r<n>   fake-dead ambush: a zombie made fake dead lies where it settles; the player is put d squares from it (the settled place) and stands still; per update:
--                  the zombie's state, fake-dead flag, crawler flag, target; the player's panic. d from 2.6 down to 0.7. Also fk_trait (the Desensitized trait, if it can be set) and
--                  fk_ctrl (an ordinary zombie that attacks, for the usual panic).
--   eat_d<d>_r<n>  a fresh human body (the game's random dead body call) and an idle zombie d squares from it, the player 20 squares away; time to the eat state.
--   eat_zbody      a dead zombie's body instead (not to be eaten); eat_share: five zombies around one human body (how many eat at once); eat_long: eating time.
--   wander_dry, wander_rain  eight idle zombies with no body and no target, positions every 5 updates for 200 s; wander squares and times from the rows.
--   sight_o<opt>_<weather>_r<n>  zombies facing a standing player at a row of distances (one each) at sight option 1, 2 or 3 and weather clear, rain, fog, rainfog (admin values 1.0).
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label zc_run3 --script tests/oracle/motion/zc_run3.lua --seconds 3500
-- Report: python3 tests/oracle/motion/zc_run3_report.py .local/motion/<run>/mod_output.jsonl
local SMOKE = false
local function N(full, smoke) if SMOKE then return smoke end return full end
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
Pz.zevery = nil
local p = Pz.player()
local C = M.CENTRE
local cell = getCell()
Pz.call(p, "setGodMod", true)
Pz.set("ZombieLore.Speed", 3)
Pz.set("ZombieLore.Sight", 2)
Pz.set("ZombieLore.Hearing", 2)

local function panic() return Pz.call(p:getStats(), "get", CharacterStat.PANIC) or 0 end
local function restoreBody()
    Pz.call(p:getBodyDamage(), "RestoreToFullHealth")
    Pz.call(p, "setHealth", 1.0)
    Pz.call(p:getStats(), "set", CharacterStat.PANIC, 0)
end
local function makeZombie(x, y, fx, fy, fake)
    local list = addZombiesInOutfit(x, y, 0, 1, "Generic01", 0, false, false, fake and true or false, false, false, false, 1.0)
    local z = list and list:size() > 0 and list:get(0) or nil
    if z and fx then
        local len = math.sqrt(fx * fx + fy * fy)
        Pz.call(z, "setForwardDirection", Vector2.new(fx / len, fy / len))
    end
    return z
end
local function setWeather(rain, fog)
    local cm = getClimateManager()
    local pr = cm:getClimateFloat(ClimateManager.FLOAT_PRECIPITATION_INTENSITY)
    local fg = cm:getClimateFloat(ClimateManager.FLOAT_FOG_INTENSITY)
    pr:setEnableAdmin(true) pr:setAdminValue(rain)
    fg:setEnableAdmin(true) fg:setAdminValue(fog)
end
local function clearWeather()
    local cm = getClimateManager()
    cm:getClimateFloat(ClimateManager.FLOAT_PRECIPITATION_INTENSITY):setEnableAdmin(false)
    cm:getClimateFloat(ClimateManager.FLOAT_FOG_INTENSITY):setEnableAdmin(false)
end
local function removeAll(zs)
    Pz.track({})
    for _, z in ipairs(zs) do M.removeZombie(z) end
end

----------------------------------------------------------------------- A: fake-dead ambush
local function awayFrom(x, y) Pz.tpHold(x, y, 0, 45) Pz.wait(20) end
local flip = 1
local function fakeTrial(tag, d, trait)
    restoreBody()
        awayFrom(C.x - 10, C.y)
    local z = makeZombie(C.x, C.y, 1, 0, true)
    if not z then Pz.log({ ev = "nozombie", tag = tag }) return end
    local lastx, still = z:getX(), 0
    for t = 1, 600 do
        Pz.wait(1)
        if math.abs(z:getX() - lastx) < 0.001 then still = still + 1 else still = 0 end
        lastx = z:getX()
        if t >= 150 and still >= 40 then break end
    end
    local zx, zy = z:getX(), z:getY()
    Pz.log({ ev = "fk_settled", tag = tag, zx = zx, zy = zy, fake = Pz.call(z, "isFakeDead"), state = Pz.call(z, "getCurrentStateName"), floor = Pz.call(z, "isOnFloor") })
    Pz.track({ z })
    Pz.rec(tag)
    local side = flip
    flip = -flip
    Pz.tpHold(zx + side * d, zy, 0, 5)
    Pz.log({ ev = "fk_start", tag = tag, d = d, side = side, dist = M.dist(p, zx, zy), panic = panic(), trait = trait or false })
    local n0, woke, last, p0 = Pz.n(), nil, panic(), panic()
    for t = 1, 300 do
        Pz.wait(1)
        local pn = panic()
        if math.abs(pn - last) >= 0.4 then Pz.log({ ev = "fk_panic", tag = tag, t = Pz.n() - n0, panic = pn, state = Pz.call(z, "getCurrentStateName") }) last = pn end
        if not woke and not Pz.call(z, "isFakeDead") then
            woke = Pz.n() - n0
            Pz.log({ ev = "fk_wake", tag = tag, t = woke, state = Pz.call(z, "getCurrentStateName"), crawl = Pz.call(z, "isCrawling"), dist = M.dist(p, z:getX(), z:getY()), panic = pn })
        end
    end
    Pz.log({ ev = "fk_end", tag = tag, d = d, woke = woke, panic_end = panic(), panic_start = p0, state = Pz.call(z, "getCurrentStateName"), crawl = Pz.call(z, "isCrawling"),
             fake = Pz.call(z, "isFakeDead"), dist = M.dist(p, z:getX(), z:getY()) })
    Pz.rec(nil)
    removeAll({ z })
    Pz.wait(20)
    restoreBody()
end
local FK_D = { 2.6, 1.8, 1.5, 1.35, 1.2, 1.0, 0.7 }
for rep = 1, N(6, 1) do
    for _, d in ipairs(FK_D) do
        if not SMOKE or d == 1.0 or d == 1.8 then fakeTrial("fk_d" .. d .. "_r" .. rep, d, false) end
    end
end
do
    local ok = pcall(function() p:getCharacterTraits():add(CharacterTrait.DESENSITIZED) end)
    local has = false
    pcall(function() has = p:hasTrait(CharacterTrait.DESENSITIZED) end)
    Pz.log({ ev = "trait_set", ok = ok, has = has })
    if ok and has then
        for rep = 1, N(6, 1) do fakeTrial("fk_trait_r" .. rep, 1.0, true) end
        pcall(function() p:getCharacterTraits():remove(CharacterTrait.DESENSITIZED) end)
    end
end

-- variant: the player walks (W held, facing the lying zombie) from 7 squares; the update and distance at which the zombie wakes, if it does
local function fakeWalk(tag)
    restoreBody()
        Pz.mouse(1100, 360)
    awayFrom(C.x - 10, C.y)
    local z = makeZombie(C.x, C.y, 1, 0, true)
    Pz.wait(200)
    local zx, zy = z:getX(), z:getY()
    Pz.tpHold(zx - 7, zy, 0, 30)
    Pz.call(p, "setForwardDirection", Vector2.new(1, 0))
    Pz.wait(30)
    Pz.track({ z })
    Pz.rec(tag)
    Pz.log({ ev = "fk_start", tag = tag, d = 7, walk = true, dist = M.dist(p, zx, zy), panic = panic() })
    Pz.key("w", true)
    local n0, woke, last = Pz.n(), nil, panic()
    for t = 1, 700 do
        Pz.wait(1)
        local d = M.dist(p, z:getX(), z:getY())
        local pn = panic()
        if math.abs(pn - last) >= 0.4 then Pz.log({ ev = "fk_panic", tag = tag, t = Pz.n() - n0, panic = pn, dist = d }) last = pn end
        if not woke and not Pz.call(z, "isFakeDead") then
            woke = Pz.n() - n0
            Pz.log({ ev = "fk_wake", tag = tag, t = woke, state = Pz.call(z, "getCurrentStateName"), dist = d, panic = pn, walk = true })
        end
        if d < 0.35 or (woke and Pz.n() - n0 > woke + 120) then break end
    end
    Pz.key("w", false)
    Pz.log({ ev = "fk_end", tag = tag, d = 7, walk = true, woke = woke, dist = M.dist(p, z:getX(), z:getY()), fake = Pz.call(z, "isFakeDead"), panic_end = panic() })
    Pz.rec(nil)
    removeAll({ z })
    Pz.wait(20)
    restoreBody()
end
for rep = 1, N(6, 1) do fakeWalk("fk_walk_r" .. rep) end
-- variant: an aware zombie (target set, the player in view) is made fake dead at distance d from the standing player
local function fakeAware(tag, d)
    restoreBody()
        awayFrom(C.x - 10, C.y)
    local z = makeZombie(C.x - 10 + d, C.y, -1, 0, false)
    Pz.track({ z })
    Pz.rec(tag)
    Pz.log({ ev = "fk_start", tag = tag, d = d, aware = true, panic = panic(), dist = M.dist(p, z:getX(), z:getY()) })
    Pz.call(z, "setFakeDead", true)
    local n0, woke, last = Pz.n(), nil, panic()
    for t = 1, 400 do
        Pz.wait(1)
        local st = Pz.call(z, "getCurrentStateName") or ""
        local pn = panic()
        if math.abs(pn - last) >= 0.4 then Pz.log({ ev = "fk_panic", tag = tag, t = Pz.n() - n0, panic = pn, state = st }) last = pn end
        if not woke and st:find("Attack") then woke = Pz.n() - n0 Pz.log({ ev = "fk_wake", tag = tag, t = woke, state = st, dist = M.dist(p, z:getX(), z:getY()), panic = pn, aware = true }) end
    end
    Pz.log({ ev = "fk_end", tag = tag, d = d, aware = true, woke = woke, fake = Pz.call(z, "isFakeDead"), crawl = Pz.call(z, "isCrawling"), panic_end = panic() })
    Pz.rec(nil)
    removeAll({ z })
    Pz.wait(20)
    restoreBody()
end
for rep = 1, N(4, 1) do
    for _, d in ipairs({ 3.0, 2.0, 1.2 }) do fakeAware("fk_aware_d" .. d .. "_r" .. rep, d) end
end
-- control: an ordinary zombie attack (usual panic)
for rep = 1, N(6, 1) do
    local tag = "fk_ctrl_r" .. rep
    restoreBody()
    awayFrom(C.x - 10, C.y)
    local z = makeZombie(C.x - 8, C.y, 1, 0, false)
    Pz.call(z, "spotted", p, true)
    Pz.track({ z })
    Pz.rec(tag)
    local n0, last, attack = Pz.n(), panic(), nil
    Pz.log({ ev = "fk_start", tag = tag, d = 0, panic = last })
    for t = 1, 500 do
        Pz.wait(1)
        local pn = panic()
        if math.abs(pn - last) >= 0.4 then Pz.log({ ev = "fk_panic", tag = tag, t = Pz.n() - n0, panic = pn, state = Pz.call(z, "getCurrentStateName") }) last = pn end
        if not attack and (Pz.call(z, "getCurrentStateName") or ""):find("Attack") then attack = Pz.n() - n0 end
        if attack and Pz.n() - n0 > attack + 90 then break end
    end
    Pz.log({ ev = "fk_end", tag = tag, d = 0, attack = attack, panic_end = panic() })
    Pz.rec(nil)
    removeAll({ z })
    Pz.wait(20)
    restoreBody()
end
Pz.call(p, "setGodMod", true)

----------------------------------------------------------------------- B: a body beside an idle zombie
Pz.set("ZombieLore.Sight", 3)
Pz.set("ZombieLore.Hearing", 3)
local EX, EY = C.x, C.y + 22          -- the zombie's place on the free north-south strip; the body lies d squares nearer the player (20 squares away)
local function bodyAt(x, y, zombieBody)
    local sq = cell:getGridSquare(math.floor(x), math.floor(y), 0)
    if not sq then return nil end
    if not zombieBody then return createRandomDeadBody(sq, 1) end
    local zz = makeZombie(x, y, 1, 0, false)
    Pz.call(zz, "setUseless", true)
    local item = instanceItem("Base.BaseballBat")
    p:getInventory():AddItem(item)
    Pz.wait(20)
    pcall(function() zz:Hit(item, p, 50, false, 1.0, false) end)
    Pz.call(zz, "setHealth", 0)
    Pz.wait(90)
    return sq:getDeadBody()
end
local function bodyOnSquare(x, y) local sq = cell:getGridSquare(math.floor(x), math.floor(y), 0) return sq and Pz.call(sq, "getDeadBody") end
local function dropBody(b) if b then Pz.call(b, "removeFromWorld") Pz.call(b, "removeFromSquare") end end
local function eatTrial(tag, d, zombieBody, maxUpdates)
    awayFrom(C.x, C.y)
    local by = EY - d
    local b = bodyAt(C.x + 0.5, by, zombieBody)
    Pz.log({ ev = "eat_setup", tag = tag, d = d, zombie_body = zombieBody or false, body = b ~= nil, human = b and not Pz.call(b, "isZombie") })
    if not b then return end
    local z = makeZombie(C.x + 0.5, EY, 0, -1, false)
    Pz.track({ z })
    Pz.rec(tag)
    local n0, ate, firstEat, leftEat = Pz.n(), 0, nil, nil
    for t = 1, maxUpdates do
        Pz.wait(1)
        local st = Pz.call(z, "getCurrentStateName") or ""
        if st == "ZombieEatBodyState" then
            ate = ate + 1
            if not firstEat then firstEat = Pz.n() - n0 end
        elseif firstEat and not leftEat then
            leftEat = Pz.n() - n0
            if maxUpdates <= 1200 then break end
        end
        if firstEat and maxUpdates <= 1200 and Pz.n() - n0 > firstEat + 90 then break end
    end
    Pz.log({ ev = "eat_end", tag = tag, d = d, zombie_body = zombieBody or false, first_eat = firstEat, left_eat = leftEat, eat_updates = ate, total = Pz.n() - n0,
             dist_end = M.dist(p, z:getX(), z:getY()), zx = z:getX(), zy = z:getY(), by = by, state = Pz.call(z, "getCurrentStateName") })
    Pz.rec(nil)
    removeAll({ z })
    dropBody(b)
    dropBody(bodyOnSquare(C.x + 0.5, by))
    Pz.wait(30)
end
for rep = 1, N(3, 1) do
    for _, d in ipairs({ 1.5, 4, 7, 9.5, 10.5, 12 }) do
        if not SMOKE or d == 4 then eatTrial("eat_d" .. d .. "_r" .. rep, d, false, 900) end
    end
end
for rep = 1, N(3, 1) do eatTrial("eat_zbody_r" .. rep, 3, true, 900) end
for rep = 1, N(3, 1) do eatTrial("eat_long_r" .. rep, 2, false, N(5200, 600)) end
for rep = 1, N(3, 1) do
    local tag = "eat_share_r" .. rep
    awayFrom(C.x, C.y)
    local b = bodyAt(C.x + 0.5, EY - 3, false)
    local zs = {}
    for i, o in ipairs({ { 0, 0 }, { 1.5, 0.5 }, { -1.5, 0.5 }, { 0.5, 1.5 }, { -0.5, -1.5 } }) do zs[#zs + 1] = makeZombie(C.x + 0.5 + o[1], EY + o[2], 0, -1, false) end
    Pz.track(zs)
    Pz.zevery = nil
    Pz.rec(tag)
    local maxEat, n0, sumEat = 0, Pz.n(), 0
    for t = 1, N(900, 300) do
        Pz.wait(1)
        local k = 0
        for _, z in ipairs(zs) do if Pz.call(z, "getCurrentStateName") == "ZombieEatBodyState" then k = k + 1 end end
        if k > maxEat then maxEat = k Pz.log({ ev = "eat_share_max", tag = tag, t = Pz.n() - n0, eaters = k }) end
        sumEat = sumEat + k
    end
    Pz.log({ ev = "eat_share_end", tag = tag, max_eaters = maxEat, mean_eaters = sumEat / N(900, 300), human = b and not Pz.call(b, "isZombie") })
    Pz.rec(nil)
    removeAll(zs)
    dropBody(b)
    dropBody(bodyOnSquare(C.x + 0.5, EY - 3))
    Pz.wait(30)
end

----------------------------------------------------------------------- C: idle wander statistics
local function wanderRun(tag, rain)
    awayFrom(C.x, C.y - 17)
    if rain then setWeather(1.0, 0) else clearWeather() end
    Pz.wait(180)
    local zs = {}
    for i = 1, 8 do
        local z = makeZombie(C.x - 1.5 + ((i % 2) * 3), C.y + 8 + (i - 1) * 1.8, 0, -1, false)
        if z then zs[#zs + 1] = z end
    end
    Pz.log({ ev = "wander_start", tag = tag, rain = rain, zombies = #zs, raining = getClimateManager():isRaining() })
    Pz.zevery = 5
    Pz.track(zs)
    Pz.rec(tag)
    Pz.wait(N(12000, 900))
    Pz.rec(nil)
    Pz.zevery = nil
    Pz.log({ ev = "wander_end", tag = tag, alive = #zs })
    removeAll(zs)
    clearWeather()
    Pz.wait(30)
end
wanderRun("wander_dry", false)
wanderRun("wander_rain", true)

----------------------------------------------------------------------- D: sight radius by option and weather
local WEATHER = { clear = { 0, 0 }, rain = { 1.0, 0 }, fog = { 0, 1.0 }, rainfog = { 1.0, 1.0 } }
local DISTANCES = { [1] = { 12, 16, 20, 24, 28, 32 }, [2] = { 8, 10, 12, 14, 16, 18, 20, 24 }, [3] = { 3, 4, 5, 6, 7, 8, 10, 12 } }
local PX, PY = C.x, C.y - 17
local function sightBatch(tag, opt, weather)
    clearWeather()
    local w = WEATHER[weather]
    if w[1] > 0 or w[2] > 0 then setWeather(w[1], w[2]) end
    Pz.set("ZombieLore.Sight", opt)
    Pz.set("ZombieLore.Hearing", 3)
    Pz.tpHold(PX, PY, 0, 45)
    Pz.call(p, "setForwardDirection", Vector2.new(0, 1))
    Pz.wait(180)
    local zs, ds = {}, DISTANCES[opt]
    for i, d in ipairs(ds) do
        local z = makeZombie(PX + ((i % 2 == 0) and 0.6 or -0.6), PY + d, 0, -1, false)
        if z then zs[#zs + 1] = z else Pz.log({ ev = "nozombie", tag = tag, d = d }) end
    end
    Pz.zevery = 6
    Pz.zcompact = true
    Pz.track(zs)
    Pz.rec(tag)
    local cm = getClimateManager()
    Pz.log({ ev = "sight_start", tag = tag, option = opt, weather = weather, rain = cm:getRainIntensity(), fog = cm:getFogIntensity(), light = cm:getDayLightStrength(), n = #zs,
             ds = ds, px = p:getX(), py = p:getY() })
    local noticed = {}
    for t = 1, N(420, 120) do
        Pz.wait(1)
        for i, z in ipairs(zs) do
            if not noticed[i] and Pz.call(z, "getTarget") ~= nil then
                noticed[i] = Pz.n()
                Pz.log({ ev = "sight_notice", tag = tag, d = ds[i], t = t, dist = M.dist(p, z:getX(), z:getY()), state = Pz.call(z, "getCurrentStateName") })
            end
        end
    end
    local out = {}
    for i, d in ipairs(ds) do out[#out + 1] = noticed[i] and 1 or 0 end
    Pz.log({ ev = "sight_end", tag = tag, option = opt, weather = weather, ds = ds, noticed = out })
    Pz.rec(nil)
    Pz.zevery = nil
    Pz.zcompact = false
    removeAll(zs)
    Pz.wait(30)
end
for rep = 1, N(4, 1) do
    for _, opt in ipairs({ 1, 3, 2 }) do
        for _, weather in ipairs({ "clear", "rain", "fog", "rainfog" }) do
            if not SMOKE or (opt ~= 2 and (weather == "clear" or weather == "fog")) then sightBatch("sight_o" .. opt .. "_" .. weather .. "_r" .. rep, opt, weather) end
        end
    end
end
clearWeather()
Pz.set("ZombieLore.Sight", 2)
Pz.set("ZombieLore.Hearing", 2)
Pz.log({ ev = "run3_done" })
if not Pz.suite then Pz.done() end
