-- ZC-RUN-2a (stock client, solo world; harness author; spec sim/zombie-catalogue.md ZC13): the game's own weapon-hit call (the one the earlier stagger scripts use) with a baseball bat on
-- standing zombies made useless, in batches of ten, 600 hits; per zombie: the flags 30 updates after the hit (knocked down, on the floor, staggering, flagged to become a crawler, dead,
-- hit part) and, for every zombie flagged as a crawler and for 60 others, the crawling flag 300 updates after the hit.
-- Not real swings: the aim key plus the left button start a swing in the stock client (the swing event fires, the attack finishes) but none of 25 zombies placed on the aim line at 0.8 to 1.5 squares
-- was hit, so the swing path is not measured here; the hit call is the game's own damage routine.
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label zc_run2a --script tests/oracle/motion/zc_run2a.lua --seconds 3000
-- Report: python3 tests/oracle/motion/zc_run2_report.py .local/motion/<run>/mod_output.jsonl (the weapon-hit section)
local SMOKE = false
local function N(full, smoke) if SMOKE then return smoke end return full end
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
Pz.zevery = nil
local p = Pz.player()
local C = M.CENTRE
Pz.call(p, "setGodMod", true)
Pz.tpHold(C.x, C.y, 0, 45)
Pz.wait(30)
for _, k in ipairs({ "Strength", "Blunt", "Axe", "SmallBlunt", "LongBlade", "SmallBlade", "Spear", "Fitness" }) do Pz.call(p, "setPerkLevelDebug", Perks[k], 0) end
local item = instanceItem("Base.BaseballBat")
p:getInventory():AddItem(item)
Pz.call(p, "setPrimaryHandItem", item)

local function flags(z)
    return { st = Pz.call(z, "getCurrentStateName"), kd = Pz.call(z, "isKnockedDown"), floor = Pz.call(z, "isOnFloor"), stag = Pz.call(z, "isStaggerBack"),
             bc = Pz.call(z, "isBecomeCrawler"), crawl = Pz.call(z, "isCrawling"), dead = Pz.call(z, "isDead"), h = Pz.call(z, "getHealth"), part = tostring(Pz.call(z, "getLastHitPart")) }
end
local hitNo = 0
for b = 1, N(60, 2) do
    local zs = {}
    for i = 1, 10 do
        local z = Pz.addZombie(C.x + 3 + (i % 5) * 1.5, C.y - 4 + math.floor(i / 5) * 3, 0, "Generic01")
        if z then Pz.call(z, "setUseless", true) Pz.call(z, "setForwardDirection", Vector2.new(-1, 0)) zs[#zs + 1] = z end
    end
    Pz.wait(10)
    local ok = {}
    for i, z in ipairs(zs) do ok[i] = pcall(function() z:Hit(item, p, 1.0, false, 1.0, false) end) end
    Pz.wait(30)
    local a = {}
    for i, z in ipairs(zs) do
        hitNo = hitNo + 1
        a[i] = flags(z)
        a[i].ev = "whit" a[i].i = hitNo a[i].batch = b a[i].call_ok = ok[i] a[i].phase = "p30"
        Pz.log(a[i])
    end
    Pz.wait(270)
    for i, z in ipairs(zs) do
        if a[i].bc or i <= 6 then
            local c = flags(z)
            c.ev = "whit" c.i = a[i].i c.batch = b c.phase = "p300"
            Pz.log(c)
        end
    end
    for _, z in ipairs(zs) do M.removeZombie(z) end
    Pz.wait(10)
end
Pz.log({ ev = "run2a_done", hits = hitNo })
if not Pz.suite then Pz.done() end
