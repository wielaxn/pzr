-- Distances of a chase and the eating of a downed player (stock client, solo world; harness author; second take of the chase part of fight_field.lua).
-- fight_field.lua left the player lying after the first attacks of its eleventh trial (the invulnerable player still ends in the lying state when its wounds pile up,
-- client-rates Z3), which voided every later trial. Here the trial ends 0.5 s after the first attack starts and the player's body is restored after every trial.
-- One zombie of one speed option stands at a given distance on one of the eight free arms of the field, facing the standing player, and is made aware of it.
-- Rows: every update, under the tag appr_k<option>_d<distance>_r<rep>. Then the eating part: three sprinters attack until the player is down, then eat the body (tag eatplayer).
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label fight_chase --script tests/oracle/motion/fight_chase.lua --seconds 1500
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

local function settle()
    Pz.tpHold(C.x, C.y, 0, 45)
    Pz.wait(30)
end
local function restoreBody()
    Pz.call(p:getBodyDamage(), "RestoreToFullHealth")
    Pz.call(p, "setHealth", 1.0)
end
local function removeAll(zs)
    Pz.track({})
    for _, z in ipairs(zs) do M.removeZombie(z) end
end

local IDLE_GIVE_UP = 180          -- updates of idling before the trial is counted as not noticed
local AFTER_ATTACK = 30           -- updates kept after the first attack starts
local MAX_UPDATES = 1500
local function approach(tag, option, d, ang)
    Pz.set("ZombieLore.Speed", option)
    restoreBody()
    settle()
    local z = M.zombie(C.x + d * math.cos(ang), C.y + d * math.sin(ang), C.x, C.y, false)
    if not z then Pz.log({ ev = "nozombie", tag = tag }) return end
    Pz.track({ z })
    Pz.call(z, "spotted", p, true)
    Pz.rec(tag)
    local n0, seen, idle = Pz.n(), nil, 0
    while Pz.n() - n0 < MAX_UPDATES do
        Pz.wait(1)
        local st = Pz.call(z, "getCurrentStateName")
        if st == "AttackState" and not seen then seen = Pz.n() end
        idle = (st == "ZombieIdleState") and idle + 1 or 0
        if seen and Pz.n() - seen > AFTER_ATTACK then break end
        if idle > IDLE_GIVE_UP then break end
        if Pz.call(z, "isDead") then break end
    end
    Pz.log({ ev = "appr_end", tag = tag, option = option, d = d, ang = ang, updates = Pz.n() - n0, attacked = seen ~= nil, upright = M.upright() })
    Pz.rec(nil)
    removeAll({ z })
    Pz.wait(20)
    restoreBody()
    local k = 0
    while not M.upright() and k < 300 do Pz.wait(1) k = k + 1 end
    if k > 0 then Pz.log({ ev = "upright_wait", tag = tag, updates = k, upright = M.upright() }) end
    return M.upright()
end

local DISTANCES = { 2.2, 3.0, 4.5, 6.5 }
local trial, alive = 0, true
for rep = 1, N(4, 1) do
    for option = 1, 3 do
        for di, d in ipairs(DISTANCES) do
            if alive and (not SMOKE or di == 2) then
                local ang = (trial % 8) * math.pi / 4
                trial = trial + 1
                alive = approach("appr_k" .. option .. "_d" .. d .. "_r" .. rep, option, d, ang)
            end
        end
    end
end
if not alive then Pz.log({ ev = "player_stuck_down" }) end

----------------------------------------------------------------------- eating the downed player
do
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
