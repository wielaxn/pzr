-- Client run: how often a run or a sprint over the low railing ends in a fall, by moodle and trait set-up (the railing of terrain2.lua).
-- The outcome is the character's own variable after the hop starts. Trials are repeated; the player is restored between them.
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local EAST = { "s", "d" }
local function stand(x, y)
    Pz.tpHold(x, y, 0, 60, 6)
    Pz.wait(60)
    M.quiet(false)
end
local function settle(cap)
    local n0 = Pz.n()
    while Pz.n() - n0 < cap do
        if Pz.call(p, "getCurrentStateName") == "IdleState" and not p:isOnFloor() and not p:isbFalling() then return Pz.n() - n0 end
        Pz.wait(1)
    end
    return -1
end
local PARTS = { "Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R", "UpperArm_L", "UpperArm_R", "Torso_Upper", "Torso_Lower", "Head", "Neck", "Groin",
    "UpperLeg_L", "UpperLeg_R", "LowerLeg_L", "LowerLeg_R", "Foot_L", "Foot_R" }
local function heal()
    p:getBodyDamage():RestoreToFullHealth()
    for _, n in ipairs(PARTS) do p:getBodyDamage():getBodyPart(BodyPartType[n]):setStiffness(0) end
    p:getStats():set(CharacterStat.ENDURANCE, 1.0)
end
-- a trial: walk up to the railing at the given gait, read the outcome the hop recorded
local function trial(label, gait, setup)
    stand(10723.5, 10275.5)
    heal()
    if setup then setup() end
    local keys = { table.unpack(gait) }
    for _, k in ipairs(EAST) do keys[#keys + 1] = k end
    Pz.rec(nil)
    M.hold(keys, true)
    local n0 = Pz.n()
    local outcome, st = nil, nil
    while Pz.n() - n0 < 160 do
        Pz.wait(1)
        st = Pz.call(p, "getCurrentStateName")
        if st == "ClimbOverFenceState" then
            outcome = p:getVariableString("ClimbFenceOutcome")
            break
        end
    end
    M.release(keys)
    Pz.log({ ev = "vault", label = label, outcome = outcome, state = st, endurance_level = p:getMoodles():getMoodleLevel(MoodleType.ENDURANCE) })
    settle(900)
end
for rep = 1, 15 do trial("run_plain", { "shift" }) end
for rep = 1, 15 do trial("sprint_plain", { "alt" }) end
for rep = 1, 15 do trial("run_endurance_low", { "shift" }, function() p:getStats():set(CharacterStat.ENDURANCE, 0.7) end) end
for rep = 1, 15 do trial("run_clumsy", { "shift" }, function() p:getCharacterTraits():add(CharacterTrait.CLUMSY) end) end
for rep = 1, 15 do trial("run_graceful", { "shift" }, function() p:getCharacterTraits():remove(CharacterTrait.CLUMSY); p:getCharacterTraits():add(CharacterTrait.GRACEFUL) end) end
if not Pz.suite then Pz.done() end
