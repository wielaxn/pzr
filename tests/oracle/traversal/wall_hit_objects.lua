-- Client run (turning audit, LOCO-WALLHIT-METAL): which fences a sprint into them knocks the character down, by the kind of fence and the side it is met on.
-- The turning audit's obstacle scripts found the stock stands against a tall metal (chain link) fence in the sprint pose where a tall wooden fence throws it down
-- (collision state, then on the back). The two differ in the tile flags: the wooden pieces carry the wall flags (WallN, WallW), the metal pieces the see-through wall
-- flags (WallNTrans, WallWTrans). One trial = a sprint (the alt key, and the direction keys) at the fence from 4.5 tiles, 250 updates; the states seen and the update
-- each began are logged under `wall` with the place, and every update is recorded under the tag.
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label wallhit --script tests/oracle/traversal/wall_hit_objects.lua
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local UPDATES = 250
local REPEATS = 2

-- (cx, cy): where the run crosses the edge line; dx, dy: the world step of the keys (screen W is north-west, WD north, D north-east, WA west, A south-west, SD east, S south-east)
local DIRS = {
    W = { keys = { "w" }, dx = -1, dy = -1 }, WD = { keys = { "w", "d" }, dx = 0, dy = -1 }, D = { keys = { "d" }, dx = 1, dy = -1 },
    WA = { keys = { "w", "a" }, dx = -1, dy = 0 }, A = { keys = { "a" }, dx = -1, dy = 1 }, SD = { keys = { "s", "d" }, dx = 1, dy = 0 },
    SA = { keys = { "s", "a" }, dx = 0, dy = 1 },
}
local CASES = {
    -- tall metal (chain link) fences: the north-edge line of y 9405 from the south, the west-edge fence of the obstacle scripts from the west
    { "tallmetal_n_WD", 10733.0, 9405.0, "WD" }, { "tallmetal_n_W", 10733.0, 9405.0, "W" }, { "tallmetal_n_D", 10733.0, 9405.0, "D" },
    { "tallmetal_w_SD", 10636.0, 9343.5, "SD" },
    -- tall wooden fences: the same sides, the wooden ones are known to throw the character down
    { "tallwood_n_WD", 10718.0, 9407.0, "WD" }, { "tallwood_n_W", 10718.0, 9407.0, "W" },
    { "tallwood_w_WA", 10724.0, 9394.5, "WA" },
    { "tallwood_n_SA", 10705.5, 9391.0, "SA" },
    -- a low fence is hopped, not hit (control)
    { "lowmetal_n_WD", 10690.0, 9373.0, "WD" },
}
local PARTS = { "Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R", "Torso_Upper", "Torso_Lower", "Head", "Neck", "Groin",
    "UpperLeg_L", "UpperLeg_R", "LowerLeg_L", "LowerLeg_R", "Foot_L", "Foot_R" }
local function heal()
    p:getBodyDamage():RestoreToFullHealth()
    for _, n in ipairs(PARTS) do p:getBodyDamage():getBodyPart(BodyPartType[n]):setStiffness(0) end
    p:getStats():set(CharacterStat.ENDURANCE, 1.0)
end
local function stateName() return Pz.call(p, "getCurrentStateName") end
local function settle(cap)
    local n0 = Pz.n()
    while Pz.n() - n0 < cap do
        if stateName() == "IdleState" and not p:isOnFloor() and not p:isbFalling() then return end
        Pz.wait(1)
    end
end

local function run(tag, cx, cy, dir)
    local d = DIRS[dir]
    local sx, sy = cx - d.dx * 4.5, cy - d.dy * 4.5
    Pz.tpHold(sx, sy, 0, 60, 6)
    local len = math.sqrt(d.dx * d.dx + d.dy * d.dy)
    Pz.call(p, "setForwardDirection", Vector2.new(d.dx / len, d.dy / len))
    Pz.wait(60)
    M.quiet(false)
    heal()
    Pz.rec(tag)
    local keys = { "alt" }
    for _, k in ipairs(d.keys) do keys[#keys + 1] = k end
    M.hold(keys, true)
    local n0, seen, order = Pz.n(), {}, {}
    while Pz.n() - n0 < UPDATES do
        Pz.wait(1)
        local st = stateName()
        if not seen[st] then seen[st] = Pz.n() - n0 order[#order + 1] = st .. "@" .. (Pz.n() - n0) end
    end
    Pz.log({ ev = "wall", tag = tag, states = table.concat(order, ","), x = p:getX(), y = p:getY(), floor = p:isOnFloor() })
    M.release({ "w", "a", "s", "d", "alt" })
    Pz.rec(nil)
    settle(700)
end

for _, c in ipairs(CASES) do
    for i = 1, REPEATS do run(string.format("wh_%s_%d", c[1], i), c[2], c[3], c[4]) end
end
Pz.done()
