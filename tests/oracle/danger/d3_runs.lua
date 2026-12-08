-- DANGER-PROBE-3 on the stock client (started with -debug; one fatal cell per session: a player pulled down or killed cannot be got up again, see tests/oracle/zombie_crowd/README.md).
-- Pz.d3 = { tag, mode, ... }. Modes:
--   dd      zombies round the player (ZombieLore.Strength `opt`, `k` zombies of which `crawlers` crawl, `speed` option, the options `dragdown` and `crawlerdrag` as booleans, `sit`: the player
--           sits on the ground, `radii` optional, `remove_at_flag`: all zombies are removed at the update the drag-down flag turns true, `god`): the rows of crowd_dd.lua plus the death timeline
--   bleed   no zombie; every part at 20 health and six parts bleeding: the player bleeds out standing (the timeline from health 0 to the body)
--   bite    one zombie in front of a player whose parts are at `hp` health (default 12): dies of a landing (the timeline from health 0 to the body); screenshots after the death
--   slow    one zombie (`speed` 1 sprinter) attacks the player in god mode; the zombie is removed when its attack ends and the player walks (w held) for 300 updates: the slow factor,
--           its timer and the displacement per update
-- Rows: options, zinfo, zt, pt, s (crowd_lib), dd, dead, tl (the timeline), ev (the death events with their update), slow, trial_end.
local L = Pz.lib("crowd_lib.lua")
local M, p, C = L.M, L.p, L.C
local Z = Pz.d3
local bd = p:getBodyDamage()
local function S(v) if v == nil then return "nil" end return tostring(v) end
local n0 = Pz.n()
local function T() return Pz.n() - n0 end
for _, name in ipairs({ "OnCharacterDeath", "OnPlayerDeath", "OnDeadBodySpawn" }) do
	pcall(function() Events[name].Add(function(a) Pz.log({ ev = "death_event", name = name, t = T(), arg = S(a):sub(1, 40) }) end) end)
end
local function bodies()
	local sq = Pz.call(p, "getCurrentSquare")
	local c = 0
	if not sq then return -1 end
	for dx = -1, 1 do for dy = -1, 1 do
		local s = getCell():getGridSquare(sq:getX() + dx, sq:getY() + dy, 0)
		local list = s and Pz.call(s, "getDeadBodys")
		if list then c = c + list:size() end
	end end
	return c
end
local function timeline(w, cap, tag)
	-- one row per update from the first update the character is dead (or its health is 0) until 600 updates after the body exists (cap updates in all)
	local deadAt, bodyAt, ovAt
	for u = 1, cap do
		Pz.wait(1)
		if w then L.step(w) end
		local hp, ov, dead = Pz.call(p, "getHealth"), Pz.call(bd, "getOverallBodyHealth"), Pz.call(p, "isDead") and true or false
		local nb = bodies()
		if not ovAt and ov and ov <= 0 then ovAt = T() end
		if not deadAt and dead then deadAt = T() end
		if not bodyAt and nb > 0 then bodyAt = T() end
		if ovAt or deadAt or bodyAt then
			Pz.log({ ev = "tl", tag = tag, t = T(), hp = hp, ov = ov, dead = dead, bodies = nb, st = S(Pz.call(p, "getCurrentStateName")), an = S(Pz.call(p, "getAnimationStateName")),
				dd = Pz.call(p, "isDeathDragDown") and true or false, floor = Pz.call(p, "isOnFloor") and true or false, react = S(Pz.call(p, "getHitReaction")) })
		end
		if bodyAt and T() - bodyAt >= 600 then break end
		if deadAt and not bodyAt and T() - deadAt > 900 then break end
	end
	Pz.log({ ev = "trial_end", tag = tag, cell = Z.mode, health0_at = ovAt, dead_at = deadAt, body_at = bodyAt })
end
local function setParts(h) for i = 0, 16 do Pz.call(bd:getBodyPart(BodyPartType.FromIndex(i)), "SetHealth", h) end end

local function zombieKind(x, y, crawler)
	L.setSpeed(Z.speed or 3)
	local z = M.zombie(x, y, p:getX(), p:getY(), crawler and true or false)
	if not z then return nil end
	z:setX(x) z:setY(y)
	Pz.call(z, "setLx", x) Pz.call(z, "setLy", y) Pz.call(z, "setNextX", x) Pz.call(z, "setNextY", y)
	return z
end

L.world(Z.god and true or false)
Pz.set("ZombieLore.Strength", Z.opt or 2)
Pz.set("ZombieLore.ZombiesDragDown", Z.dragdown ~= false)
Pz.set("ZombieLore.ZombiesCrawlersDragDown", Z.crawlerdrag and true or false)
L.settle()
L.restoreBody()
Pz.call(p, "setAsleep", false)
if Z.sit then Pz.call(p, "setSitOnGround", true) Pz.wait(30) end
L.optionNote(Z.tag)

if Z.mode == "dd" then
	local k, radius = Z.k, Z.radius or 2.5
	local zs = {}
	local a0 = (k * 1.3 + (Z.opt or 2)) % (2 * math.pi)
	for i = 1, k do
		local a = a0 + (i - 1) * 2 * math.pi / k
		local rr = (Z.radii and Z.radii[i]) or radius
		local crawl = i <= (Z.crawlers or 0)
		local z = zombieKind(p:getX() + rr * math.cos(a), p:getY() + rr * math.sin(a), crawl)
		if z then zs[#zs + 1] = z end
	end
	L.engage(zs)
	L.zinfo(Z.tag, zs)
	local w = L.watch(Z.tag, zs, 6)
	local ddAt, removed
	for u = 1, Z.cap or 2400 do
		Pz.wait(1)
		local t, att = L.step(w)
		if Pz.call(p, "isDeathDragDown") and not ddAt then
			ddAt = t
			local parts = {}
			for i, z in ipairs(zs) do parts[#parts + 1] = string.format("%d:%s:%.2f", i, L.short(Pz.call(z, "getCurrentStateName")), L.dist(p, z)) end
			Pz.log({ ev = "dd", tag = Z.tag, t = t, att = att, z = table.concat(parts, ";"), surround = S(Pz.call(p, "getSurroundingAttackingZombies")) })
			if Z.remove_at_flag then L.clear(zs) removed = t end
		end
		if Z.remove_at_flag and removed and t - removed < 200 then
			Pz.log({ ev = "after_remove", tag = Z.tag, t = t, dd = Pz.call(p, "isDeathDragDown") and true or false, st = S(Pz.call(p, "getCurrentStateName")), dead = Pz.call(p, "isDead") and true or false })
		end
		if Pz.call(p, "isDead") then
			Pz.log({ ev = "dead", tag = Z.tag, t = t, dd = ddAt, hp = Pz.call(p, "getHealth") })
			break
		end
	end
	timeline(w, 1300, Z.tag)
	Pz.log({ ev = "trial_end2", tag = Z.tag, k = k, crawlers = Z.crawlers or 0, opt = Z.opt, dd = ddAt, att = table.concat(w.attacks, ","), dragdown = Z.dragdown ~= false, sit = Z.sit and true or false })
elseif Z.mode == "bleed" then
	setParts(Z.hp or 20)
	for _, n in ipairs({ "Hand_L", "Hand_R", "ForeArm_L", "UpperArm_R", "Torso_Lower", "UpperLeg_L" }) do
		local bp = bd:getBodyPart(BodyPartType[n])
		Pz.call(bp, "setCut", true) Pz.call(bp, "setBleedingTime", 30)
	end
	Pz.log({ ev = "bleed_start", t = T(), ov = Pz.call(bd, "getOverallBodyHealth"), nb = Pz.call(bd, "getNumPartsBleeding") })
	timeline(nil, 3000, Z.tag)
elseif Z.mode == "bite" then
	setParts(Z.hp or 12)
	local z = zombieKind(p:getX() + 0.7, p:getY(), false)
	L.engage({ z })
	Pz.call(p, "setForwardDirection", Vector2.new(1, 0))
	local shots = { 0, 60, 120, 180, 240, 300, 360, 480 }
	local deadAt
	for u = 1, 1500 do
		Pz.wait(1)
		local ov = Pz.call(bd, "getOverallBodyHealth")
		if not deadAt and Pz.call(p, "isDead") then deadAt = T() Pz.log({ ev = "dead", tag = Z.tag, t = T() }) end
		if deadAt then
			local k = T() - deadAt
			for _, s in ipairs(shots) do if s == k then Pz.shot(string.format("death_%04d", k)) end end
			if k > 660 then break end
		end
		local nb = bodies()
		Pz.log({ ev = "tl", tag = Z.tag, t = T(), hp = Pz.call(p, "getHealth"), ov = ov, dead = Pz.call(p, "isDead") and true or false, bodies = nb,
			st = S(Pz.call(p, "getCurrentStateName")), an = S(Pz.call(p, "getAnimationStateName")), zs = S(Pz.call(z, "getCurrentStateName")) })
	end
	Pz.log({ ev = "trial_end", tag = Z.tag, cell = "bite", dead_at = deadAt })
elseif Z.mode == "parts" then
	for _, h in ipairs({ 90, 70, 50, 40, 30, 25, 20, 15 }) do
		setParts(h)
		local row = { ev = "parts", h = h }
		for k = 1, 4 do
			Pz.wait(1)
			row["ov" .. k] = Pz.call(bd, "getOverallBodyHealth")
			row["hp" .. k] = Pz.call(p, "getHealth")
			row["dead" .. k] = Pz.call(p, "isDead") and true or false
		end
		Pz.log(row)
		if Pz.call(p, "isDead") then break end
		Pz.wait(60)
		L.restoreBody()
		Pz.wait(10)
	end
elseif Z.mode == "slow" then
	L.world(true)
	local z = zombieKind(p:getX() + 0.7, p:getY(), false)
	L.engage({ z })
	local attackEnd, started
	for u = 1, 400 do
		Pz.wait(1)
		local st = S(Pz.call(z, "getCurrentStateName"))
		if st == "AttackState" then started = started or T() end
		Pz.log({ ev = "slow_attack", tag = Z.tag, t = T(), zs = st, sf = Pz.call(p, "getSlowFactor"), stm = Pz.call(p, "getSlowTimer"), st = S(Pz.call(p, "getCurrentStateName")) })
		if started and st ~= "AttackState" and T() - started > 20 then attackEnd = T() break end
	end
	if not Z.keep then L.clear({ z }) end
	Pz.log({ ev = "slow_zombie_removed", tag = Z.tag, t = T(), sf = Pz.call(p, "getSlowFactor"), stm = Pz.call(p, "getSlowTimer"), attack_start = started, attack_end = attackEnd })
	-- wait out the bite reaction, then walk
	L.recover(900)
	Pz.wait(10)
	local x0, y0 = p:getX(), p:getY()
	Pz.key("w", true)
	local lx, ly = x0, y0
	for u = 1, 300 do
		Pz.wait(1)
		local x, y = p:getX(), p:getY()
		Pz.log({ ev = "slow", tag = Z.tag, u = u, t = T(), step = math.sqrt((x - lx) ^ 2 + (y - ly) ^ 2), sf = Pz.call(p, "getSlowFactor"), stm = Pz.call(p, "getSlowTimer"),
			an = S(Pz.call(p, "getAnimationStateName")), ws = Pz.call(p, "getVariableFloat", "WalkSpeed", -1), rs = Pz.call(p, "getVariableFloat", "RunSpeed", -1) })
		lx, ly = x, y
	end
	Pz.key("w", false)
	Pz.log({ ev = "trial_end", tag = Z.tag, cell = "slow" })
end
