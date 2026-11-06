-- Melee swings of the real client at a standing zombie (combat wave, spec writer; oracle only). For each swing the script logs the swing, the hit events
-- (damage claimed, body part, weapon), the target's health, the attacker's endurance, the weapon's condition and the experience before and after.
-- Run: python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label swing --script tests/oracle/motion/swing.lua --seconds 1500
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local C = M.CENTRE
Pz.call(p, "setGodMod", true)

local trial = "none"
local SKILLS = { "Axe", "Blunt", "SmallBlunt", "LongBlade", "SmallBlade", "Spear", "Strength", "Fitness", "Aiming" }

local function xpOf(perk) return p:getXp():getXP(Perks[perk]) end
local function xpNow()
    local t = {}
    for _, k in ipairs(SKILLS) do t[k] = xpOf(k) end
    return t
end
local function xpDelta(a, b)
    local t = {}
    for k, v in pairs(b) do if v ~= a[k] then t[k] = v - a[k] end end
    return t
end

Events.OnWeaponSwing.Add(function(chr, weapon)
    if chr == p then Pz.log({ ev = "swing", tag = trial, weapon = weapon and weapon:getFullType() }) end
end)
Events.OnWeaponHitCharacter.Add(function(attacker, target, weapon, damage)
    if attacker == p then Pz.log({ ev = "hitchar", tag = trial, damage = damage, health = target:getHealth(), weapon = weapon and weapon:getFullType() }) end
end)
Events.OnHitZombie.Add(function(z, attacker, part, weapon)
    if attacker == p then Pz.log({ ev = "hitzombie", tag = trial, part = tostring(part) }) end
end)
Events.OnWeaponHitXp.Add(function(owner, weapon, hitObject, damage, hitCount)
    if owner == p then Pz.log({ ev = "hitxp", tag = trial, damage = damage, count = hitCount }) end
end)
Events.OnPlayerAttackFinished.Add(function(chr, weapon)
    if chr == p then Pz.log({ ev = "attack_finished", tag = trial }) end
end)
local finished = 0
Events.OnPlayerAttackFinished.Add(function(chr, weapon) if chr == p then finished = finished + 1 end end)

local function setSkills(levels)
    for _, k in ipairs(SKILLS) do Pz.call(p, "setPerkLevelDebug", Perks[k], levels[k] or 0) end
end

-- one trial: `count` swings with `weapon` at a zombie one and a bit tiles in front
local function swings(tag, weapon, both, count, opts)
    opts = opts or {}
    trial = tag
    Pz.tpHold(C.x, C.y, 0, 45)
    Pz.wait(30)
    setSkills(opts.levels or {})
    local item = instanceItem(weapon)
    p:getInventory():AddItem(item)
    Pz.call(p, "setPrimaryHandItem", item)
    Pz.call(p, "setSecondaryHandItem", both and item or nil)
    Pz.mouse(opts.mouse_x or 900, opts.mouse_y or 360)
    Pz.key("ctrl", true)
    Pz.wait(20)
    local f = p:getForwardDirection()
    local fx, fy = f:getX(), f:getY()
    Pz.log({ ev = "trial", tag = tag, weapon = weapon, both = both, fx = fx, fy = fy, cond = item:getCondition(), crit = item:getCriticalChance(), level = p:getWeaponLevel() })
    for i = 1, count do
        Pz.call(p:getStats(), "set", CharacterStat.ENDURANCE, opts.endurance or 1.0)
        Pz.call(p:getStats(), "set", CharacterStat.PANIC, opts.panic or 0)
        Pz.call(p:getStats(), "set", CharacterStat.STRESS, opts.stress or 0)
        Pz.call(p:getBodyDamage():getBodyPart(BodyPartType.Hand_R), "setAdditionalPain", opts.pain or 0)
        local z = Pz.addZombie(p:getX() + (opts.dist or 1.1) * fx, p:getY() + (opts.dist or 1.1) * fy, 0, "Generic01")
        if not z then Pz.log({ ev = "nozombie", tag = tag }) break end
        Pz.call(z, "setCanWalk", false)
        Pz.call(z, "setUseless", true)
        Pz.call(z, "setHealth", opts.health or 100)
        Pz.call(z, "setForwardDirection", Vector2.new(-fx, -fy))
        Pz.wait(15)
        local x0, h0, e0, c0, k0, n0 = xpNow(), z:getHealth(), p:getStats():get(CharacterStat.ENDURANCE), item:getCondition(), p:getZombieKills(), finished
        Pz.button(true) Pz.wait(4) Pz.button(false)
        local waited = 0
        while finished == n0 and waited < 150 do Pz.wait(1) waited = waited + 1 end
        Pz.wait(10)
        local m = p:getMoodles()
        Pz.log({ ev = "swing_done", tag = tag, i = i, moodles = { m:getMoodleLevel(MoodleType.ENDURANCE), m:getMoodleLevel(MoodleType.PANIC), m:getMoodleLevel(MoodleType.STRESS), m:getMoodleLevel(MoodleType.PAIN) }, waited = waited, dh = h0 - z:getHealth(), health = z:getHealth(), dead = z:isDead(),
                 dendurance = p:getStats():get(CharacterStat.ENDURANCE) - e0, dcond = item:getCondition() - c0, dkills = p:getZombieKills() - k0,
                 dxp = xpDelta(x0, xpNow()), staggered = z:isStaggerBack(), knocked = z:isKnockedDown(), floor = z:isOnFloor(), react = tostring(z:getHitReaction()) })
        M.removeZombie(z)
        Pz.wait(10)
    end
    Pz.key("ctrl", false)
    Pz.wait(10)
end

local N = 12
swings("bat_both", "Base.BaseballBat", true, N)
swings("bat_one", "Base.BaseballBat", false, N)
swings("axe", "Base.Axe", true, N)
swings("knife", "Base.KitchenKnife", false, N)
swings("machete", "Base.Machete", false, N)
swings("sledge", "Base.Sledgehammer", true, N)
swings("crowbar", "Base.Crowbar", false, N)
for _, lv in ipairs({ 3, 7, 10 }) do swings("bat_blunt" .. lv, "Base.BaseballBat", true, N, { levels = { Blunt = lv } }) end
for _, lv in ipairs({ 0, 10 }) do swings("bat_strength" .. lv, "Base.BaseballBat", true, N, { levels = { Strength = lv } }) end
for _, e in ipairs({ 0.7, 0.4, 0.2, 0.05 }) do swings("bat_endurance" .. e, "Base.BaseballBat", true, N, { endurance = e }) end
for _, v in ipairs({ 40, 90 }) do swings("bat_panic" .. v, "Base.BaseballBat", true, N, { panic = v }) end
for _, v in ipairs({ 0.6, 1.0 }) do swings("bat_stress" .. v, "Base.BaseballBat", true, N, { stress = v }) end
for _, v in ipairs({ 30, 70 }) do swings("bat_armpain" .. v, "Base.BaseballBat", true, N, { pain = v }) end
swings("bat_dist2", "Base.BaseballBat", true, N, { dist = 1.9 })
swings("bat_weakzombie", "Base.BaseballBat", true, N, { health = 3 })
if not Pz.suite then Pz.done() end
