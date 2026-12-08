-- ZOMBIE-CROWD, the fatal cell (stock client started with -debug, solo world): ONE trial per client session, because a player pulled down dies and cannot be got up again
-- (the animation stays in its death clip, the keys do nothing: tried five ways, see README.md). The player is NOT in god mode. Pz.zc = { tag, opt, k, speed, keys, radius, cap }:
--   opt    the ZombieLore.Strength option (1 Superhuman, 2 Normal, 3 Weak); read when the zombies are made and again at an attack
--   k      the number of zombies, evenly round the player at `radius` (default 2.5) tiles, made aware at once
--   speed  the ZombieLore.Speed option (1 sprinter, 2 fast shambler, 3 shambler)
--   keys   the player's keys from the update the first zombie begins an attack: none, w, shift_w, space (the shove key, every second), click (every second)
--   radii  optional list: the distance of each zombie (zombie i at radii[i], the rest at `radius`), so that the last one arrives late
--   cap    updates the cell lasts at most (default 3600); it ends 300 updates after the player is dead
-- Rows: options, zinfo, zt (zombie state changes), pt (player state, drag-down flag, dead, health, attackers), s (samples every 6 updates), dd (the first update the flag is true, with the
-- zombies' states and distances), dead, keys_on, trial_end.
local L = Pz.lib("crowd_lib.lua")
local M, p, C = L.M, L.p, L.C
local Z = Pz.zc
L.world(false)
Pz.set("ZombieLore.Strength", Z.opt)
L.settle()
L.restoreBody()
local k, radius = Z.k, Z.radius or 2.5
local zs = {}
local a0 = (Z.k * 1.3 + Z.opt) % (2 * math.pi)
for i = 1, k do
	local a = a0 + (i - 1) * 2 * math.pi / k
	local rr = (Z.radii and Z.radii[i]) or radius
	local z = L.zombieAt(p:getX() + rr * math.cos(a), p:getY() + rr * math.sin(a), p:getX(), p:getY(), Z.speed)
	if z then zs[#zs + 1] = z end
end
L.engage(zs)
L.optionNote(Z.tag)
L.zinfo(Z.tag, zs)
local w = L.watch(Z.tag, zs, 6)
local keysOn, ddAt, deadAt = nil, nil, nil
local function keyLoop()
	if Z.keys == "w" then Pz.key("w", true)
	elseif Z.keys == "shift_w" then Pz.key("shift", true) Pz.key("w", true)
	elseif Z.keys == "space" then while true do Pz.key("space", true) Pz.wait(4) Pz.key("space", false) Pz.wait(56) end
	elseif Z.keys == "click" then while true do Pz.button(true) Pz.wait(4) Pz.button(false) Pz.wait(56) end end
end
for u = 1, Z.cap or 3600 do
	Pz.wait(1)
	local t, att = L.step(w)
	if att > 0 and not keysOn and Z.keys and Z.keys ~= "none" then
		keysOn = t
		Pz.log({ ev = "keys_on", tag = Z.tag, t = t, keys = Z.keys, px = p:getX() - C.x, py = p:getY() - C.y })
		Pz.spawn(keyLoop)
	end
	if Pz.call(p, "isDeathDragDown") and not ddAt then
		ddAt = t
		local parts = {}
		for i, z in ipairs(zs) do parts[#parts + 1] = string.format("%d:%s:%.2f", i, L.short(Pz.call(z, "getCurrentStateName")), L.dist(p, z)) end
		Pz.log({ ev = "dd", tag = Z.tag, t = t, att = att, z = table.concat(parts, ";") })
	end
	if Pz.call(p, "isDead") and not deadAt then deadAt = t Pz.log({ ev = "dead", tag = Z.tag, t = t, dd = ddAt }) end
	if deadAt and t - deadAt >= 300 then break end
end
Pz.log({ ev = "trial_end", tag = Z.tag, cell = "dd", opt = Z.opt, k = k, speed = Z.speed, keys = Z.keys or "none", made = #zs, dd = ddAt, dead = deadAt, attacks = table.concat(w.attacks, ","),
	hp = Pz.call(p, "getHealth"), px = p:getX() - C.x, py = p:getY() - C.y })
Pz.key("w", false) Pz.key("shift", false)
