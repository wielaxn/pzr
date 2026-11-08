-- Stagger length by weapon, Strength level and the side the hit comes from (stock client, solo world; harness author; follow-up of fight_field.lua part stagger).
-- The first run showed three lengths (0.683, 0.717 and 1.017 s) that do not follow the stagger-time modifier in a straight line: this run walks the modifier in small steps
-- (the baseball bat at Strength 0 to 10) and tries other weapons, and hits from the front and from behind. Each set: `reps` zombies (made useless, unable to walk, health 100),
-- one hit by the game's hit call, the zombie's state recorded for 4 seconds.
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label fight_stagger --script tests/oracle/motion/fight_stagger.lua --seconds 900
local SMOKE = false
local function N(full, smoke) if SMOKE then return smoke end return full end
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local C = M.CENTRE
Pz.call(p, "setGodMod", true)
Pz.set("ZombieLore.Sight", 2)
Pz.set("ZombieLore.Hearing", 2)
Pz.set("ZombieLore.Speed", 3)

local function settle()
    Pz.tpHold(C.x, C.y, 0, 45)
    Pz.wait(30)
end
local function removeAll(zs)
    Pz.track({})
    for _, z in ipairs(zs) do M.removeZombie(z) end
end

local function staggerSet(tag, weapon, strength, reps, side)
    settle()
    Pz.call(p, "setPerkLevelDebug", Perks.Strength, strength)
    local item = instanceItem(weapon)
    p:getInventory():AddItem(item)
    Pz.call(p, "setPrimaryHandItem", item)
    Pz.log({ ev = "stagger_set", tag = tag, weapon = weapon, strength = strength, side = side, push = Pz.call(item, "getPushBackMod"), level = Pz.call(p, "getWeaponLevel"),
             hitmod = Pz.call(p, "getHittingMod"), category = Pz.call(item, "getCategories") and tostring(Pz.call(item, "getCategories")) or nil })
    for i = 1, reps do
        local z = Pz.addZombie(C.x + 3, C.y, 0, "Generic01")
        if not z then Pz.log({ ev = "nozombie", tag = tag }) break end
        Pz.call(z, "setCanWalk", false)
        Pz.call(z, "setUseless", true)
        Pz.call(z, "setHealth", 100)
        local face = (side == "back") and 1 or -1
        Pz.call(z, "setForwardDirection", Vector2.new(face, 0))
        Pz.track({ z })
        Pz.rec(tag .. "_r" .. i)
        Pz.wait(30)
        local ok, ret = pcall(function() return z:Hit(item, p, 1.0, false, 1.0, false) end)
        Pz.log({ ev = "stagger_hit", tag = tag .. "_r" .. i, ok = ok, ret = ok and ret or tostring(ret), mod = Pz.call(z, "getStaggerTimeMod"), hit_time = Pz.call(z, "getHitTime"),
                 stag = Pz.call(z, "isStaggerBack"), force = Pz.call(z, "getHitForce"), part = tostring(Pz.call(z, "getLastHitPart")) })
        Pz.wait(240)
        Pz.rec(nil)
        removeAll({ z })
        Pz.wait(20)
    end
end

for _, s in ipairs({ 0, 2, 4, 5, 6, 8, 10 }) do staggerSet("batfront_s" .. s, "Base.BaseballBat", s, N(3, 1), "front") end
staggerSet("batback_s5", "Base.BaseballBat", 5, N(3, 1), "back")
staggerSet("batback_s0", "Base.BaseballBat", 0, N(3, 1), "back")
for _, s in ipairs({ 0, 5, 10 }) do staggerSet("axe_s" .. s, "Base.Axe", s, N(3, 1), "front") end
for _, s in ipairs({ 0, 10 }) do staggerSet("sledge_s" .. s, "Base.Sledgehammer", s, N(3, 1), "front") end
for _, w in ipairs({ { "handaxe", "Base.HandAxe" }, { "plank", "Base.Plank" }, { "golf", "Base.GolfClub" }, { "machete", "Base.Machete" } }) do
    staggerSet(w[1] .. "_s5", w[2], 5, N(3, 1), "front")
end
Pz.call(p, "setPerkLevelDebug", Perks.Strength, 0)

-- the recent-hit counter over two and a half minutes: the first run saw no fall in 60 seconds. Zombies made useless next to the player and zombies with their own mind
-- (poor sight and hearing) 17 squares away, hit 1, 3 and 5 times, read every 10 seconds.
do
    settle()
    local item = instanceItem("Base.BaseballBat")
    p:getInventory():AddItem(item)
    Pz.call(p, "setPrimaryHandItem", item)
    Pz.set("ZombieLore.Sight", 3) Pz.set("ZombieLore.Hearing", 3)
    local groups, all = {}, {}
    for _, group in ipairs({ "useless", "minded" }) do
        local x0, y0 = C.x + 3, C.y
        if group == "minded" then x0, y0 = C.x - 17.5, C.y end
        local zs = {}
        for i = 1, 3 do
            local z = Pz.addZombie(x0, y0 + (i - 2) * 2.5, 0, "Generic01")
            if group == "useless" then Pz.call(z, "setCanWalk", false) Pz.call(z, "setUseless", true) end
            Pz.call(z, "setHealth", 100)
            zs[i] = z
            all[#all + 1] = z
        end
        groups[group] = zs
    end
    Pz.track(all)
    Pz.wait(30)
    for _, zs in pairs(groups) do
        for i, k in ipairs({ 1, 3, 5 }) do
            for _ = 1, k do
                pcall(function() zs[i]:Hit(item, p, 1.0, false, 1.0, false) end)
                Pz.wait(15)
            end
        end
    end
    local t0 = Pz.n()
    for s = 0, N(15, 2) do
        for group, zs in pairs(groups) do
            Pz.log({ ev = "hitcount", group = group, t = Pz.n() - t0, s = s * 10, v1 = Pz.call(zs[1], "getHitTime"), v3 = Pz.call(zs[2], "getHitTime"), v5 = Pz.call(zs[3], "getHitTime"),
                     st1 = Pz.call(zs[1], "getCurrentStateName") })
        end
        Pz.wait(600)
    end
    removeAll(all)
end
if not Pz.suite then Pz.done() end
