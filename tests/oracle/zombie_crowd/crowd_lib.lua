-- ZOMBIE-CROWD, shared helpers (stock client, solo world, through tools/oracle/client_motion.py; see README.md of this folder).
-- Loaded by crowd_runs.lua and crowd_dd.lua with Pz.lib("crowd_lib.lua"). Every call to the game goes through Pz.call or a pcall: a Lua error thrown in a
-- client started with -debug freezes the world for good, so nothing here may call a missing method.
local M = Pz.lib("lib.lua")
local L = { M = M, C = M.CENTRE }
local p = Pz.player()
L.p = p

-- the game's own state names, shortened for the sample rows
local SHORT = { AttackState = "A", LungeState = "L", WalkTowardState = "W", PathFindState = "P", ZombieIdleState = "I", StaggerBackState = "S",
	ZombieEatBodyState = "E", ClimbOverFenceState = "C", ClimbOverWallState = "C", ClimbThroughWindowState = "C", ThumpState = "T",
	FakeDeadZombieState = "D", ZombieFallDownState = "F", ZombieOnGroundState = "G", ZombieGetUpState = "U", ZombieHitReactionState = "H", BurntToDeath = "B" }
function L.short(name)
	name = tostring(name)
	return SHORT[name] or ("?" .. name:gsub("State$", ""):sub(1, 10))
end

function L.try(f, ...) local ok, v = pcall(f, ...) if ok then return v end return nil end

-- speed option of the stock (ZombieLore.Speed): 1 sprinter, 2 fast shambler, 3 shambler; the creation reads it
function L.setSpeed(option) Pz.set("ZombieLore.Speed", option) end

-- the settings every cell starts with: noon, the sight and hearing options at Normal, nobody in the world, the player upright in the middle of the field
function L.world(god)
	M.quiet(false)
	M.holdHour(12)
	Pz.set("ZombieLore.Sight", 2)
	Pz.set("ZombieLore.Hearing", 2)
	L.god(god)
end

function L.god(on)
	Pz.noGod = not on
	Pz.call(p, "setGodMod", on and true or false)
end

function L.restoreBody()
	Pz.call(p:getBodyDamage(), "RestoreToFullHealth")
	Pz.call(p, "setHealth", 1.0)
end

function L.settle()
	Pz.tpHold(L.C.x, L.C.y, 0, 45)
	Pz.wait(30)
end

-- wait (up to `cap` updates) until the player is neither dead nor lying nor in a hit reaction; the updates waited are returned
function L.recover(cap)
	local k = 0
	while k < (cap or 900) do
		local st = Pz.call(p, "getCurrentStateName")
		if M.upright() and st ~= "PlayerHitReactionState" then break end
		Pz.wait(1)
		k = k + 1
	end
	return k
end

-- a zombie of the speed option `option` at (x, y) facing (fx, fy); the spawn lands at a random point of its square, so the place is set again and read back
function L.zombieAt(x, y, fx, fy, option)
	if option then L.setSpeed(option) end
	local z = M.zombie(x, y, fx, fy, false)
	if not z then return nil end
	z:setX(x) z:setY(y)
	Pz.call(z, "setLx", x) Pz.call(z, "setLy", y) Pz.call(z, "setNextX", x) Pz.call(z, "setNextY", y)
	return z
end

-- the offsets of `count` places on spiral arms round the player (the golden angle, radii near to far): the same as tools/parity/client_window/window_checks.py ring_places
function L.ringPlaces(count, near, far)
	local out = {}
	for i = 0, count - 1 do
		local r = near + (far - near) * math.sqrt((i + 0.5) / count)
		local a = i * 2.399963
		out[#out + 1] = { math.floor(r * math.cos(a) * 100 + 0.5) / 100, math.floor(r * math.sin(a) * 100 + 0.5) / 100 }
	end
	return out
end

-- the zombies are made, tracked, and made aware of the player; returns the list
function L.engage(list)
	Pz.track(list)
	for _, z in ipairs(list) do Pz.call(z, "spotted", p, true) end
	return list
end

function L.clear(list)
	Pz.track({})
	for _, z in ipairs(list) do M.removeZombie(z) end
	Pz.wait(30)
end

function L.dist(a, b) return math.sqrt((a:getX() - b:getX()) ^ 2 + (a:getY() - b:getY()) ^ 2) end

-- the watcher: one step per update logs every state change of every zombie ("zt": update since the start, zombie index, old and new state, distance to the player), every change
-- of the player's state ("pt") and, every `every` updates, a sample ("s": the player's place relative to the field's middle, its state, health, and every zombie as index:x:y:state)
function L.watch(tag, zs, every)
	local w = { tag = tag, zs = zs, every = every or 6, n0 = Pz.n(), last = {}, plast = nil, attacks = {}, dd = nil, dead = nil }
	for i = 1, #zs do w.attacks[i] = 0 end
	return w
end

local function playerSig()
	return tostring(Pz.call(p, "getCurrentStateName")):gsub("^Player", ""):gsub("State$", "") .. "/" .. tostring(Pz.call(p, "getAnimationStateName"))
end

function L.step(w)
	local t = Pz.n() - w.n0
	local attackers = 0
	for i, z in ipairs(w.zs) do
		local st = Pz.call(z, "getCurrentStateName")
		if st == "AttackState" then attackers = attackers + 1 end
		if w.last[i] ~= st then
			if st == "AttackState" then w.attacks[i] = w.attacks[i] + 1 end
			Pz.log({ ev = "zt", tag = w.tag, t = t, z = i, from = L.short(w.last[i]), to = L.short(st), d = L.dist(p, z) })
			w.last[i] = st
		end
	end
	local sig = playerSig()
	local dd = Pz.call(p, "isDeathDragDown") and true or false
	local dead = Pz.call(p, "isDead") and true or false
	if sig ~= w.plast or dd ~= w.dd or dead ~= w.dead then
		Pz.log({ ev = "pt", tag = w.tag, t = t, sig = sig, dd = dd, dead = dead, hp = Pz.call(p, "getHealth"), att = attackers,
			floor = Pz.call(p, "isOnFloor") and true or false })
		w.plast, w.dd, w.dead = sig, dd, dead
	end
	if t % w.every == 0 then
		local parts = {}
		for i, z in ipairs(w.zs) do
			parts[#parts + 1] = string.format("%d:%.3f:%.3f:%s", i, z:getX() - L.C.x, z:getY() - L.C.y, L.short(w.last[i]))
		end
		Pz.log({ ev = "s", tag = w.tag, t = t, px = p:getX() - L.C.x, py = p:getY() - L.C.y, ps = sig, hp = Pz.call(p, "getHealth"), att = attackers, z = table.concat(parts, ";") })
	end
	return t, attackers
end

-- the zombies' kinds and places as they stand when the cell starts
function L.zinfo(tag, zs)
	local parts = {}
	for i, z in ipairs(zs) do
		parts[#parts + 1] = string.format("%d:%.3f:%.3f:%s:%s", i, z:getX() - L.C.x, z:getY() - L.C.y, tostring(Pz.call(z, "getSpeedType")), tostring(Pz.call(z, "getWalkType")))
	end
	Pz.log({ ev = "zinfo", tag = tag, n = #zs, z = table.concat(parts, ";"), px = p:getX() - L.C.x, py = p:getY() - L.C.y })
end

function L.optionNote(tag)
	local so = getSandboxOptions()
	local function opt(name) local o = L.try(function() return so:getOptionByName(name) end) return o and tostring(Pz.call(o, "getValue")) or "nil" end
	Pz.log({ ev = "options", tag = tag, strength = opt("ZombieLore.Strength"), speed = opt("ZombieLore.Speed"), sight = opt("ZombieLore.Sight"), hearing = opt("ZombieLore.Hearing"),
		dragdown = opt("ZombieLore.ZombiesDragDown"), crawlerdrag = opt("ZombieLore.ZombiesCrawlersDragDown"), god = Pz.call(p, "isGodMod") and true or false })
end

return L
