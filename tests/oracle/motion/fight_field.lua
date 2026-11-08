-- Fight measurements in the open field (stock client, solo world; harness author). Five parts, each its own record tag family:
-- NOTE: the chase part (appr_*) of this script voided itself after its eleventh trial (the invulnerable player ended lying); use fight_chase.lua for the distances. The knock, stagger, hitcount parts are valid; the eat (dead body) part found no eating.
--   knock_*    lying time of zombies knocked down by script (batches of eight, one zombie speed option per batch)       -> item 2
--   stagger_*  the length of the stagger after a hit by weapon and Strength level (the hit call of the game's own damage code) -> item 3
--   hitcount   the zombie's recent-hit counter read every second after 1, 3 and 5 hits                                 -> item 7
--   eat_*      a zombie that finds a dead body: its path while it eats, from four bearings                              -> item 8
--   appr_*     one zombie from a known distance toward the standing player: where the lunge starts, where the first attack starts, where it stops -> item 1
-- The player is invulnerable (god mode) and stands still in the open field. Zombies that must not attack are made useless and unable to walk.
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label fight_field --script tests/oracle/motion/fight_field.lua --seconds 2400
-- (the smoke copy sets SMOKE to true: counts cut to a few trials; used once to see the script runs)
local SMOKE = false
local PARTS = nil     -- nil: all parts; a set such as { eat = true } runs only those (knock, stagger, hitcount, eat, appr)
local function want(name) return PARTS == nil or PARTS[name] end
local function N(full, smoke) if SMOKE then return smoke end return full end

local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local C = M.CENTRE
Pz.call(p, "setGodMod", true)
Pz.set("ZombieLore.Sight", 2)         -- normal sight and hearing (the stock sandbox default is a random mix)
Pz.set("ZombieLore.Hearing", 2)

local function settle()
    Pz.tpHold(C.x, C.y, 0, 45)
    Pz.wait(30)
end

local function waitUpright(tag)
    local n = 0
    while not M.upright() and n < 900 do Pz.wait(1) n = n + 1 end
    if n > 0 then Pz.log({ ev = "upright_wait", tag = tag, updates = n }) end
end

local function removeAll(zs)
    Pz.track({})
    for _, z in ipairs(zs) do M.removeZombie(z) end
end

----------------------------------------------------------------------- part 2: lying time after a knock-down
local function knockBatch(tag, option, count)
    Pz.set("ZombieLore.Speed", option)
    settle()
    Pz.zcompact = true
    local zs = {}
    for i = 1, count do
        local a = 2 * math.pi * i / count
        local z = M.zombie(C.x + 12 * math.cos(a), C.y + 12 * math.sin(a), C.x + 24 * math.cos(a), C.y + 24 * math.sin(a), false)
        if z then zs[#zs + 1] = z end
    end
    Pz.track(zs)
    Pz.rec(tag)
    Pz.wait(30)
    Pz.log({ ev = "knock", tag = tag, zombies = #zs, option = option })
    for _, z in ipairs(zs) do Pz.call(z, "setKnockedDown", true) end
    Pz.wait(570)
    Pz.rec(nil)
    removeAll(zs)
    Pz.zcompact = false
    Pz.wait(30)
end
for batch = 1, want("knock") and N(3, 1) or 0 do
    for option = 1, 3 do knockBatch("knock_k" .. option .. "_b" .. batch, option, N(8, 3)) end
end

----------------------------------------------------------------------- part 3: stagger length by weapon and Strength
local STAGGER_SETS = {
    { "bat_s5", "Base.BaseballBat", 5 }, { "bat_s0", "Base.BaseballBat", 0 }, { "bat_s10", "Base.BaseballBat", 10 },
    { "sledge_s5", "Base.Sledgehammer", 5 }, { "axe_s5", "Base.Axe", 5 }, { "knife_s5", "Base.KitchenKnife", 5 }, { "crowbar_s5", "Base.Crowbar", 5 },
}
local function staggerSet(tag, weapon, strength, reps)
    Pz.set("ZombieLore.Speed", 3)
    settle()
    Pz.call(p, "setPerkLevelDebug", Perks.Strength, strength)
    local item = instanceItem(weapon)
    p:getInventory():AddItem(item)
    Pz.call(p, "setPrimaryHandItem", item)
    Pz.log({ ev = "stagger_set", tag = tag, weapon = weapon, strength = strength, push = Pz.call(item, "getPushBackMod"), level = Pz.call(p, "getWeaponLevel"), hitmod = Pz.call(p, "getHittingMod") })
    for i = 1, reps do
        local z = Pz.addZombie(C.x + 3, C.y, 0, "Generic01")
        if not z then Pz.log({ ev = "nozombie", tag = tag }) break end
        Pz.call(z, "setCanWalk", false)
        Pz.call(z, "setUseless", true)
        Pz.call(z, "setHealth", 100)
        Pz.call(z, "setForwardDirection", Vector2.new(-1, 0))
        Pz.track({ z })
        Pz.rec(tag .. "_r" .. i)
        Pz.wait(30)
        local h0 = Pz.call(z, "getHealth")
        local ok, ret = pcall(function() return z:Hit(item, p, 1.0, false, 1.0, false) end)
        Pz.log({ ev = "stagger_hit", tag = tag .. "_r" .. i, ok = ok, ret = ok and ret or tostring(ret), mod = Pz.call(z, "getStaggerTimeMod"), hit_time = Pz.call(z, "getHitTime"),
                 stag = Pz.call(z, "isStaggerBack"), kd = Pz.call(z, "isKnockedDown"), floor = Pz.call(z, "isOnFloor"), dh = h0 - (Pz.call(z, "getHealth") or h0),
                 force = Pz.call(z, "getHitForce"), react = tostring(Pz.call(z, "getHitReaction")) })
        Pz.wait(240)
        Pz.rec(nil)
        removeAll({ z })
        Pz.wait(20)
    end
end
for _, s in ipairs(STAGGER_SETS) do
    if want("stagger") and (not SMOKE or s[1] == "bat_s5" or s[1] == "knife_s5") then staggerSet(s[1], s[2], s[3], N(6, 2)) end
end
Pz.call(p, "setPerkLevelDebug", Perks.Strength, 0)

----------------------------------------------------------------------- part 7: the recent-hit counter over time
if want("hitcount") then
    -- two groups: zombies made useless (no mind of their own) next to the player, and zombies with their own mind (poor sight and hearing) 17 squares away
    local item = instanceItem("Base.BaseballBat")
    p:getInventory():AddItem(item)
    Pz.call(p, "setPrimaryHandItem", item)
    for _, group in ipairs({ "useless", "minded" }) do
        settle()
        local x0, y0 = C.x + 3, C.y
        if group == "minded" then
            x0, y0 = C.x - 17.5, C.y
            Pz.set("ZombieLore.Sight", 3) Pz.set("ZombieLore.Hearing", 3)
        end
        local zs, hits = {}, { 1, 3, 5 }
        for i, k in ipairs(hits) do
            local z = Pz.addZombie(x0, y0 + (i - 2) * 2.5, 0, "Generic01")
            if group == "useless" then Pz.call(z, "setCanWalk", false) Pz.call(z, "setUseless", true) end
            Pz.call(z, "setHealth", 100)
            zs[i] = z
        end
        Pz.track(zs)
        Pz.wait(30)
        for i, k in ipairs(hits) do
            for _ = 1, k do
                pcall(function() zs[i]:Hit(item, p, 1.0, false, 1.0, false) end)
                Pz.wait(15)
            end
        end
        local t0 = Pz.n()
        for s = 0, N(60, 10) do
            Pz.log({ ev = "hitcount", group = group, t = Pz.n() - t0, s = s, v1 = Pz.call(zs[1], "getHitTime"), v3 = Pz.call(zs[2], "getHitTime"), v5 = Pz.call(zs[3], "getHitTime"),
                     h1 = Pz.call(zs[1], "getHealth"), h3 = Pz.call(zs[2], "getHealth"), h5 = Pz.call(zs[3], "getHealth"), st1 = Pz.call(zs[1], "getCurrentStateName") })
            Pz.wait(60)
        end
        removeAll(zs)
        Pz.wait(30)
    end
    Pz.set("ZombieLore.Sight", 2) Pz.set("ZombieLore.Hearing", 2)
end

----------------------------------------------------------------------- part 8: eating a dead body
local function bodyOn(x, y)
    local sq = getCell():getGridSquare(math.floor(x), math.floor(y), 0)
    if not sq then return nil end
    return Pz.call(sq, "getDeadBody")
end
local function eatTrial(tag, bearing, dist, bx, by)
    Pz.set("ZombieLore.Speed", 3)
    Pz.set("ZombieLore.Sight", 3)       -- poor sight and hearing: the zombie should not be drawn to the standing player 17 squares away
    Pz.set("ZombieLore.Hearing", 3)
    Pz.tpHold(C.x, C.y, 0, 45)
    Pz.wait(30)
    local item = instanceItem("Base.BaseballBat")
    p:getInventory():AddItem(item)
    local a = Pz.addZombie(bx, by, 0, "Generic01")
    if not a then Pz.log({ ev = "nozombie", tag = tag }) return end
    Pz.call(a, "setCanWalk", false) Pz.call(a, "setUseless", true)
    Pz.track({ a })
    Pz.wait(20)
    pcall(function() a:Hit(item, p, 50, false, 1.0, false) end)
    Pz.call(a, "setHealth", 0)
    Pz.wait(90)
    local body = bodyOn(bx, by)
    Pz.log({ ev = "body", tag = tag, found = body ~= nil, x = body and Pz.call(body, "getX"), y = body and Pz.call(body, "getY"), dead = Pz.call(a, "isDead") })
    Pz.track({})
    local bz = Pz.addZombie(bx + dist * math.cos(bearing), by + dist * math.sin(bearing), 0, "Generic01")
    if not bz then Pz.log({ ev = "nozombie", tag = tag }) return end
    local dx, dy = -math.cos(bearing), -math.sin(bearing)
    Pz.call(bz, "setForwardDirection", Vector2.new(dx, dy))
    Pz.track({ bz })
    Pz.rec(tag)
    local n0, ate = Pz.n(), 0
    for _ = 1, N(1500, 500) do
        Pz.wait(1)
        if Pz.call(bz, "getCurrentStateName") == "ZombieEatBodyState" then ate = ate + 1 end
        if ate > 900 then break end
    end
    Pz.log({ ev = "eat_end", tag = tag, ate_updates = ate, total = Pz.n() - n0, body_x = bx, body_y = by, bearing = bearing, dist = dist })
    Pz.rec(nil)
    removeAll({ bz })
    if a then M.removeZombie(a) end
    if body then Pz.call(body, "removeFromWorld") Pz.call(body, "removeFromSquare") end
    Pz.wait(30)
end
if want("eat") then
    local BX, BY = C.x - 17.5, C.y
    local bearings = { 0, math.pi / 2, math.pi, 3 * math.pi / 2 }
    for rep = 1, 1 do
        for k, b in ipairs(bearings) do
            if k <= 2 then eatTrial("eat_b" .. k .. "_r" .. rep, b + (rep - 1) * 0.5, 1.8, BX, BY) end
        end
    end
end

Pz.set("ZombieLore.Sight", 2)         -- back to the normal options for the chase
Pz.set("ZombieLore.Hearing", 2)
----------------------------------------------------------------------- part 1: distances of a chase
local function approach(tag, option, d, ang)
    Pz.set("ZombieLore.Speed", option)
    settle()
    local z = M.zombie(C.x + d * math.cos(ang), C.y + d * math.sin(ang), C.x, C.y, false)
    if not z then Pz.log({ ev = "nozombie", tag = tag }) return end
    Pz.track({ z })
    Pz.call(z, "spotted", p, true)
    Pz.rec(tag)
    local n0, seen = Pz.n(), nil
    while Pz.n() - n0 < 1800 do
        Pz.wait(1)
        if Pz.call(z, "getCurrentStateName") == "AttackState" and not seen then seen = Pz.n() end
        if seen and Pz.n() - seen > 100 then break end
        if Pz.call(z, "isDead") then break end
    end
    Pz.log({ ev = "appr_end", tag = tag, option = option, d = d, ang = ang, updates = Pz.n() - n0, attacked = seen ~= nil })
    Pz.rec(nil)
    removeAll({ z })
    Pz.wait(30)
    waitUpright(tag)
end
local DISTANCES = { 2.2, 3.0, 4.5, 6.5 }
for rep = 1, want("appr") and N(3, 1) or 0 do
    for option = 1, 3 do
        for di, d in ipairs(DISTANCES) do
            if not SMOKE or di == 2 then approach("appr_k" .. option .. "_d" .. d .. "_r" .. rep, option, d, (rep - 1) * 2.1 + di * 0.4) end
        end
    end
end

----------------------------------------------------------------------- part 8b: eating the downed player (last: the player does not get up again)
if want("eatplayer") then
    Pz.set("ZombieLore.Speed", 1)
    settle()
    local zs = {}
    for i, a in ipairs({ math.pi, math.pi / 3, -math.pi / 3 }) do
        zs[#zs + 1] = M.zombie(C.x + 2.5 * math.cos(a), C.y + 2.5 * math.sin(a), C.x, C.y, false)
    end
    Pz.track(zs)
    for _, z in ipairs(zs) do Pz.call(z, "spotted", p, true) end
    Pz.rec("eatplayer")
    local n0, down = Pz.n(), nil
    while Pz.n() - n0 < N(4000, 900) do
        Pz.wait(1)
        if not down and not M.upright() then down = Pz.n() Pz.log({ ev = "player_down", tag = "eatplayer", t = down - n0 }) end
        if down and Pz.n() - down > N(2400, 300) then break end
    end
    Pz.log({ ev = "eatplayer_end", tag = "eatplayer", down = down and (down - n0), updates = Pz.n() - n0 })
    Pz.rec(nil)
    removeAll(zs)
end

if not Pz.suite then Pz.done() end
