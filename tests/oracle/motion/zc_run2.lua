-- ZC-RUN-2 (stock client, solo world; harness author; spec sim/zombie-catalogue.md ZC14; the weapon-hit half, ZC13, is zc_run2a.lua):
--   B  vehicle hits: the game's own hit-by-vehicle call on zombies at 6 stated speeds, 50 invulnerable zombies and 25 with their own health per speed (batches of 7); per zombie: ever staggering,
--      ever knocked down or on the floor, ever flagged to become a crawler, crawling at the end, health lost.
--   C  driven hits: a real car (engine started through the script, W held on the hidden display, speed held by pressing and releasing W) driven at a row of five standing zombies at 5 target speeds,
--      the car's speed read at the update each zombie first enters a collision state (cross-check of B with real collisions; passes that miss are logged).
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label zc_run2 --script tests/oracle/motion/zc_run2.lua --seconds 3500
-- Report: python3 tests/oracle/motion/zc_run2_report.py .local/motion/<run>/mod_output.jsonl
local SMOKE = false
local function N(full, smoke) if SMOKE then return smoke end return full end
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
Pz.zevery = nil
local p = Pz.player()
local C = M.CENTRE
Pz.call(p, "setGodMod", true)
Pz.set("ZombieLore.Sight", 2)
Pz.set("ZombieLore.Hearing", 2)
Pz.set("ZombieLore.Speed", 3)

local function flags(z)
    return { st = Pz.call(z, "getCurrentStateName"), kd = Pz.call(z, "isKnockedDown"), floor = Pz.call(z, "isOnFloor"), stag = Pz.call(z, "isStaggerBack"),
             bc = Pz.call(z, "isBecomeCrawler"), crawl = Pz.call(z, "isCrawling"), dead = Pz.call(z, "isDead"), h = Pz.call(z, "getHealth"),
             part = tostring(Pz.call(z, "getLastHitPart")) }
end

----------------------------------------------------------------------- B: vehicle hits by the game's own call
local function spawnCar(x, y, dir)
    local sq = getCell():getGridSquare(math.floor(x), math.floor(y), 0)
    local ok, v = pcall(function() return addVehicleDebug("Base.CarNormal", dir or IsoDirections.N, nil, sq) end)
    if ok and v then return v end
    return nil
end
local function makeZombie(x, y, invulnerable)
    local list = addZombiesInOutfit(x, y, 0, 1, "Generic01", 0, false, false, false, false, invulnerable and true or false, false, 1.0)
    if list and list:size() > 0 then return list:get(0) end
    return nil
end
local function vehicleBatch(speed, count, invulnerable)
    Pz.tpHold(C.x, C.y, 0, 45)
    Pz.wait(20)
    local v = spawnCar(C.x - 9, C.y)
    if not v then Pz.log({ ev = "nocar", speed = speed }) return end
    Pz.wait(20)
    local zs = {}
    for i = 1, count do
        local z = makeZombie(v:getX() + 3.0, C.y - 3 + (i - 1) * (6 / math.max(count - 1, 1)), invulnerable)
        if z then Pz.call(z, "setUseless", true) zs[#zs + 1] = z end
    end
    Pz.wait(30)
    local seen = {}
    for i, z in ipairs(zs) do seen[i] = { stag = false, down = false, bc = false, states = {} } end
    local h0 = {}
    for i, z in ipairs(zs) do h0[i] = Pz.call(z, "getHealth") end
    for i, z in ipairs(zs) do pcall(function() z:onHitByVehicle(v, speed, Vector2.new(1, 0), Vector2.new(1, 0)) end) end
    for t = 1, 420 do
        Pz.wait(1)
        if t % 2 == 0 then
            for i, z in ipairs(zs) do
                local s = seen[i]
                local st = Pz.call(z, "getCurrentStateName") or ""
                if Pz.call(z, "isStaggerBack") or st:find("Stagger") or st:find("VehicleCollision") then s.stag = true end
                if Pz.call(z, "isKnockedDown") or Pz.call(z, "isOnFloor") or st:find("FallDown") or st:find("OnGround") then s.down = true end
                if Pz.call(z, "isBecomeCrawler") then s.bc = true end
                if s.states[#s.states] ~= st then s.states[#s.states + 1] = st end
            end
        end
    end
    for i, z in ipairs(zs) do
        local s = seen[i]
        Pz.log({ ev = "vhit", speed = speed, invulnerable = invulnerable and true or false, stag = s.stag, down = s.down, bc = s.bc, crawl = Pz.call(z, "isCrawling") and true or false, dead = Pz.call(z, "isDead") and true or false,
                 dh = (h0[i] or 0) - (Pz.call(z, "getHealth") or 0), states = table.concat(s.states, ">") })
    end
    for _, z in ipairs(zs) do M.removeZombie(z) end
    pcall(function() v:permanentlyRemove() end)
    Pz.wait(20)
end
for _, speed in ipairs({ 3, 6, 10, 15, 20, 25 }) do
    for b = 1, N(7, 1) do vehicleBatch(speed, N(7, 3), true) end         -- 49 + 1 invulnerable zombies per speed
    vehicleBatch(speed, 1, true)
    for b = 1, N(3, 1) do vehicleBatch(speed, N(7, 3), false) end        -- 21 + 4 zombies with their own health per speed
    vehicleBatch(speed, 4, false)
end

----------------------------------------------------------------------- C: driven hits
-- a lane of free squares three wide from y0 to y0 + 26 (objects and solid squares are what stopped the first test cars)
local function laneClear(x, y0)
    local c = getCell()
    for y = y0 - 2, y0 + 27 do
        for dx = -2, 2 do
            local sq = c:getGridSquare(math.floor(x) + dx, y, 0)
            if not sq or sq:getObjects():size() > 1 or Pz.call(sq, "isSolid") or Pz.call(sq, "getVehicleContainer") then return false end
        end
    end
    return true
end
local function findLane(y0)
    for _, off in ipairs({ 0, 6, -6, 12, -12, 3, -3, 9, -9, 15, -15 }) do
        if laneClear(C.x + off, y0) then return math.floor(C.x + off) + 0.5 end
    end
    return nil
end
local function drivePass(target, rep)
    local tag = "drive_" .. target .. "_r" .. rep
    Pz.call(p, "setGodMod", true)
    Pz.tpHold(C.x, C.y, 0, 45)
    Pz.wait(30)
    local y0 = math.floor(C.y) - 16
    local x0 = findLane(y0)
    if not x0 then Pz.log({ ev = "nolane", tag = tag }) return end
    local v = spawnCar(x0, y0, IsoDirections.S)
    if not v then Pz.log({ ev = "nocar", tag = tag }) return end
    Pz.wait(30)
    local zs = {}
    for i = 1, 5 do
        local z = Pz.addZombie(v:getX() - 1.6 + (i - 1) * 0.8, y0 + 22, 0, "Generic01")
        if z then Pz.call(z, "setUseless", true) Pz.call(z, "setHealth", 100) zs[#zs + 1] = z end
    end
    pcall(function() v:setKeysInIgnition(true) v:setHotwired(true) end)
    pcall(function() v:enter(0, p) end)
    Pz.wait(30)
    for attempt = 1, 4 do
        pcall(function() v:tryStartEngine(true) v:engineDoStarting() end)
        Pz.wait(120)
        if v:isEngineRunning() then break end
    end
    Pz.log({ ev = "drive_start", tag = tag, target = target, lane = x0, running = tostring(v:isEngineRunning()), invehicle = p:getVehicle() ~= nil, vx = v:getX(), vy = v:getY(), zs = #zs })
    Pz.track({})
    local hit, first = {}, {}
    for i = 1, #zs do hit[i] = false end
    local held = false
    local n0 = Pz.n()
    Pz.key("w", true) held = true
    for t = 1, 1800 do
        Pz.wait(1)
        local sp = v:getCurrentSpeedKmHour()
        if held and sp >= target + 0.5 then Pz.key("w", false) held = false
        elseif not held and sp < target - 0.5 then Pz.key("w", true) held = true end
        for i, z in ipairs(zs) do
            if not hit[i] then
                local st = Pz.call(z, "getCurrentStateName") or ""
                if st:find("VehicleCollision") or Pz.call(z, "isStaggerBack") or Pz.call(z, "isOnFloor") then
                    hit[i] = true
                    first[#first + 1] = i
                    Pz.log({ ev = "dhit", tag = tag, target = target, i = i, t = Pz.n() - n0, speed = sp, state = st, vy = v:getY(), zy = z:getY() })
                end
            end
        end
        if #first >= 1 and t > 0 and (Pz.n() - n0) > 0 and sp < 0.5 then break end
        if t > 300 and v:getY() < y0 + 0.5 then break end
    end
    if held then Pz.key("w", false) end
    Pz.wait(240)
    for i, z in ipairs(zs) do
        local f = flags(z)
        f.ev = "dhit_end" f.tag = tag f.target = target f.i = i f.hit = hit[i]
        Pz.log(f)
    end
    Pz.log({ ev = "drive_end", tag = tag, target = target, hits = #first, vy = v:getY() })
    pcall(function() v:exit(p) end)
    for _, z in ipairs(zs) do M.removeZombie(z) end
    pcall(function() v:permanentlyRemove() end)
    Pz.wait(30)
end
for rep = 1, N(5, 1) do
    for _, target in ipairs({ 5, 10, 15, 20, 25 }) do drivePass(target, rep) end
end
Pz.log({ ev = "run2_done" })
if not Pz.suite then Pz.done() end
