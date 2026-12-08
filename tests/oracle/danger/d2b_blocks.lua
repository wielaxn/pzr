-- DANGER-PROBE-2 part II (stock client, -debug, the player not in god mode, naked): Pz.d2b = { n = trials per cell, cells = { names } }.
--   swing    the player (a bat, aiming with ctrl) clicks `swing_at` updates after the zombie's attack starts, so that its swing is under way at the collision moment (33 updates after
--            the attack start); the zombie stands in front. Row: whether a wound landed, the player's states.
--   reach    at the update before the collision (attack start + 32 for a crawler; + 58 for a standing zombie, whose wound lands about 60 updates after its attack state begins when it was made 0.7 squares away) the zombie is moved so that its distance to the player is `d` (0.9, 1.0, 1.05, 1.1; crawler 1.0, 1.2, 1.3, 1.4), along the
--            direction it stood in; row: wound or not
-- Rows: d2b (cell, i, d, wound kind, the zombie's state changes, the player's reaction texts).
local L = Pz.lib("crowd_lib.lua")
local M, p, C = L.M, L.p, L.C
local G = Pz.d2b or { n = 4, cells = { "reach_1.0" } }
local bd = p:getBodyDamage()
local function S(v) if v == nil then return "nil" end return tostring(v) end
local KINDS = { { "bitten", "b" }, { "isCut", "c" }, { "scratched", "s" }, { "isDeepWounded", "d" } }
local function snap()
	local out = {}
	local parts = Pz.call(bd, "getBodyParts")
	if parts then for i = 0, parts:size() - 1 do
		local bp = parts:get(i)
		local k = ""
		for _, kk in ipairs(KINDS) do if Pz.call(bp, kk[1]) then k = k .. kk[2] end end
		out[i + 1] = { k = k, name = S(Pz.call(bp, "getType")) }
	end end
	return out
end
local function woundNow(before)
	for i, a in ipairs(snap()) do if before[i] and a.k ~= before[i].k then return a.k, a.name end end
	return nil
end
local function reset()
	L.recover(900)
	L.restoreBody()
	Pz.call(p, "setPrimaryHandItem", nil) Pz.call(p, "setSecondaryHandItem", nil)
	Pz.call(p:getStats(), "set", CharacterStat.PAIN, 0)
	Pz.call(p:getStats(), "set", CharacterStat.ENDURANCE, 1.0)
	Pz.call(p:getStats(), "set", CharacterStat.PANIC, 0)
	Pz.call(p:getStats(), "set", CharacterStat.STRESS, 0)
	Pz.key("ctrl", false)
end
local function trial(name, i, opts)
	reset()
	L.settle()
	reset()
	Pz.call(p, "setForwardDirection", Vector2.new(1, 0))
	Pz.wait(3)
	if opts.bat then
		local item = instanceItem("Base.BaseballBat")
		p:getInventory():AddItem(item)
		Pz.call(p, "setPrimaryHandItem", item)
		Pz.call(p, "setSecondaryHandItem", item)
	end
	local z
	if opts.crawler then
		L.setSpeed(3)
		z = M.zombie(p:getX() + 0.7, p:getY(), p:getX(), p:getY(), true)
		if z then z:setX(p:getX() + 0.7) z:setY(p:getY()) end
	else
		z = L.zombieAt(p:getX() + 0.7, p:getY(), p:getX(), p:getY(), 3)
	end
	if not z then Pz.log({ ev = "nozombie", tag = name }) return end
	L.engage({ z })
	local before = snap()
	local zs, react, lastZ, lastR = {}, {}, nil, ""
	local atk, wk, wpart, moved, swung
	for u = 1, 300 do
		Pz.wait(1)
		local st = S(Pz.call(z, "getCurrentStateName"))
		if st ~= lastZ then zs[#zs + 1] = L.short(st) .. "@" .. u lastZ = st if st == "AttackState" and not atk then atk = u end end
		local r = S(Pz.call(p, "getHitReaction"))
		if r ~= lastR then react[#react + 1] = (r == "" and "-" or r) .. "@" .. u lastR = r end
		if opts.reach and atk and not moved and u >= atk + (opts.crawler and 32 or 58) then
			moved = true
			local zx, zy = z:getX(), z:getY()
			local dx, dy = zx - p:getX(), zy - p:getY()
			local len = math.sqrt(dx * dx + dy * dy)
			local nx, ny = p:getX() + dx / len * opts.reach, p:getY() + dy / len * opts.reach
			z:setX(nx) z:setY(ny)
			Pz.call(z, "setLx", nx) Pz.call(z, "setLy", ny) Pz.call(z, "setNextX", nx) Pz.call(z, "setNextY", ny)
		end
		if opts.swing and atk and not swung and u >= atk + opts.swing then
			swung = u
			Pz.mouse(900, 360)
			Pz.key("ctrl", true)
			Pz.wait(2)
			Pz.button(true) Pz.wait(2) Pz.button(false)
		end
		if not wk then wk, wpart = woundNow(before) end
		if atk and u - atk > 110 then break end
	end
	Pz.key("ctrl", false)
	Pz.log({ ev = "d2b", tag = name, i = i, zs = table.concat(zs, ","), react = table.concat(react, ","), wk = wk, wpart = wpart, atk = atk, swung = swung and (swung - (atk or 0)) or nil, reach = opts.reach, crawler = opts.crawler and true or false })
	L.clear({ z })
end
local CELLS = {}
for _, d in ipairs({ { "0.9", 0.9 }, { "1.0", 1.0 }, { "1.05", 1.05 }, { "1.1", 1.1 } }) do CELLS["reach_" .. d[1]] = { reach = d[2] } end
for _, d in ipairs({ { "1.0", 1.0 }, { "1.2", 1.2 }, { "1.3", 1.3 }, { "1.4", 1.4 } }) do CELLS["crawler_reach_" .. d[1]] = { reach = d[2], crawler = true } end
CELLS.swing_10 = { swing = 10, bat = true }
CELLS.swing_20 = { swing = 20, bat = true }
CELLS.swing_none = { bat = true }
L.world(false)
Pz.set("ZombieLore.ZombiesDragDown", false)
Pz.set("ZombieLore.Strength", 2)
Pz.log({ ev = "d2b_start", n = G.n })
for rep = 1, G.n do for _, name in ipairs(G.cells) do trial(name, rep, CELLS[name]) end end
Pz.log({ ev = "d2b_end" })
