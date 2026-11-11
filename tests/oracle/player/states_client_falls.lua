-- Client run (stock client, solo world, quiet): the player's falls, knock-downs, bumps, hit reactions and sitting, with the state names and
-- durations in updates and the body readings after each. Run with:
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label pfalls --script tests/oracle/player/states_client_falls.lua
-- (holds .local/client.lock; the player-oracle lock is taken by the caller; see tests/oracle/player/README.txt for the order).
-- Every trial is recorded under a tag at every update; the readings after are events ("ev"). Never use god mode (it changes damage).
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
local function bd() return p:getBodyDamage() end
local PARTS = { "Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R", "Torso_Upper", "Torso_Lower", "Head", "Neck", "Groin",
    "UpperLeg_L", "UpperLeg_R", "LowerLeg_L", "LowerLeg_R", "Foot_L", "Foot_R" }
local function wounds()
    local t = {}
    for _, name in ipairs(PARTS) do
        local bp = bd():getBodyPart(BodyPartType[name])
        local k = {}
        if bp:scratched() then k[#k + 1] = "scratch" end
        if bp:isDeepWounded() then k[#k + 1] = "deep" end
        if bp:isCut() then k[#k + 1] = "cut" end
        if bp:getFractureTime() > 0 then k[#k + 1] = "fracture" end
        if bp:getStiffness() > 0 then k[#k + 1] = "stiff" end
        if #k > 0 then t[#t + 1] = name .. ":" .. table.concat(k, "+") end
    end
    return table.concat(t, ",")
end
local function heal()
    bd():RestoreToFullHealth()
    for _, name in ipairs(PARTS) do local bp = bd():getBodyPart(BodyPartType[name]); bp:setStiffness(0) end
    p:getStats():set(CharacterStat.ENDURANCE, 1.0)
end
local function state() return Pz.call(p, "getCurrentStateName") end
-- the action context is not a Lua-visible object in this build (the call fails with "reportEvent of non-table"): the event is tried and the failure logged,
-- the state machine is then driven by the variables the same lines set
local function report(name)
    local ok, err = pcall(function() p:getActionContext():reportEvent(name) end)
    if not ok then Pz.log({ ev = "event_unavailable", name = name, error = tostring(err) }) end
end
local function stand()
    Pz.tpHold(C.x, C.y, 0, 60, 6)
    Pz.wait(60)
    M.quiet(false)
end
-- wait until the player is idle on its feet again (cap in updates)
local function settle(cap)
    local n0 = Pz.n()
    while Pz.n() - n0 < (cap or 900) do
        local st = state()
        if st == "IdleState" and not p:isOnFloor() and not p:isbFalling() then return Pz.n() - n0 end
        Pz.wait(1)
    end
    return -1
end
local function fill_to(frac)
    local inv = p:getInventory()
    inv:Remove("Base.Hammer")
    local mx = inv:getMaxWeight()
    local n = 0
    while inv:getCapacityWeight() < frac * mx and n < 300 do inv:AddItem("Base.Hammer"); n = n + 1 end
end
local function empty_load() local inv = p:getInventory(); while inv:contains("Base.Hammer") do inv:Remove("Base.Hammer") end end

-- ---- A. falls: set the height above the floor and let the player drop
local HEIGHTS = { 0.4, 0.6, 1.0, 1.6, 2.0, 2.6 }
for _, load in ipairs({ 0 }) do      -- loaded falls are measured on the server (pf1_doland); 300 hammers froze the client at the first loaded fall (2026-11-10)
    for _, h in ipairs(HEIGHTS) do
        for rep = 1, (load == 0 and 1 or 2) do
            stand(); heal(); empty_load(); if load > 0 then fill_to(load) end
            local tag = string.format("fall_h%.1f_l%d_r%d", h, load * 10, rep)
            Pz.rec(tag)
            Pz.wait(5)
            local h0 = bd():getHealth()
            Pz.log({ ev = "fall_start", tag = tag, h = h, load = load, weight = p:getInventory():getCapacityWeight(), maxw = p:getInventory():getMaxWeight(), health = h0 })
            p:setZ(h); Pz.call(p, "setLastZ", h)
            local n0 = Pz.n()
            while Pz.n() - n0 < 400 and (p:getZ() > 0.001 or Pz.n() - n0 < 3) do Pz.wait(1) end
            local fall_updates = Pz.n() - n0
            local landed = Pz.n()
            local sev = Pz.call(p, "getFallSpeedSeverity")
            local lfs = Pz.call(p, "getImpactIsoSpeed")
            local up = settle(900)
            Pz.log({ ev = "fall_end", tag = tag, h = h, load = load, fall_updates = fall_updates, getup_updates = up, severity = tostring(sev), impact = lfs,
                health = bd():getHealth(), drop = h0 - bd():getHealth(), wounds = wounds(), dead = p:isDead(), state = state() })
            Pz.rec(nil)
            if p:isDead() then return end
        end
    end
end

-- ---- C. sitting on the ground, then getting up by pressing a movement key
stand(); heal(); empty_load()
Pz.rec("sit")
Pz.wait(10)
Pz.log({ ev = "sit_start" })
p:setSitOnGround(true)
report("EventSitOnGround")
Pz.wait(240)
Pz.log({ ev = "sit_pressed_key", state = state() })
M.hold({ "w" }, true); Pz.wait(120); M.release({ "w" }); settle(600)
Pz.rec(nil)

-- ---- E. knocked down (the flag a critical hit or a vehicle sets), get up by itself
for rep = 1, 3 do
    stand(); heal()
    Pz.rec("knockdown_" .. rep)
    Pz.wait(10)
    Pz.log({ ev = "knockdown_start", rep = rep })
    p:setKnockedDown(true)
    p:setReanimateTimer(20.0)
    local n = settle(1200)
    Pz.log({ ev = "knockdown_end", rep = rep, updates = n })
    Pz.rec(nil)
end

-- ---- F. bumped: a short stagger and the bump fall (the variables the character code sets before it reports the event)
for _, fall in ipairs({ false, true }) do
    for rep = 1, 3 do
        stand(); heal()
        local tag = "bump_" .. (fall and "fall" or "stagger") .. "_" .. rep
        Pz.rec(tag)
        Pz.wait(10)
        Pz.log({ ev = "bump_start", tag = tag, fall = fall })
        p:setBumpType("left")
        p:setVariable("BumpDone", false)
        if fall then p:setBumpFall(true); p:setVariable("TripObstacleType", "zombie") end
        report("wasBumped")
        local n = settle(900)
        Pz.log({ ev = "bump_end", tag = tag, updates = n, wounds = wounds() })
        Pz.rec(nil)
    end
end

-- ---- G. hit reaction (the plain reaction a blow leaves)
for rep = 1, 3 do
    stand(); heal()
    Pz.rec("hitreact_" .. rep)
    Pz.wait(10)
    p:setHitReaction("HitReaction")
    report("washit")
    local n = settle(600)
    Pz.log({ ev = "hitreact_end", rep = rep, updates = n })
    Pz.rec(nil)
end
if not Pz.suite then Pz.done() end
