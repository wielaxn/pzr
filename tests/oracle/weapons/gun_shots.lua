-- WPN-PROBE-GUN-2 (and the parts of GUN-1 that a shot shows) on the stock client (spec/sim/weapon-firearms.md WF1, WF2, WF8 to WF12; QUESTIONS weapon.gun.ballistics.001,
-- weapon.gun.runs.001, weapon.gun.hitroll.001, weapon.gun.tritium.001): real aimed shots (the aim key and a real mouse click, as combat_client.lua) at a zombie placed
-- at a measured point on the aim line. One "g2_shot" line per shot: the gun, the Aiming level, the zombie's real distance along the aim line and its lateral offset
-- (read after the zombie stood for the settle updates), the aim delay and the recoil delay at the click, the events of the shot with their updates (OnWeaponSwing,
-- OnWeaponSwingHitPoint, OnHitZombie with the part, OnWeaponHitCharacter with the damage), the zombie's health lost, the gun's rounds before and after.
-- Blocks (Pz.g2.blocks names the ones to run; Pz.g2.n is the shots per cell):
--   share   a gun at the distances 1, 3, 6, 10, 15 tiles and at the gun's own range -1, +1 (zombie placed exactly, a fresh zombie each shot); sandbox option
--           FirearmUseDamageChance 1 (a failed roll is no hit), so the hit list is the roll's successes
--   lateral a pistol at 2 and 5 tiles with the zombie off the aim line by 0 to 0.8 tiles (the target query's width)
--   line    two zombies on the line (3 and 6 tiles), which ones are hit (pistol, shotgun)
--   options a pistol at 6 tiles under the sandbox options 2 and 3 of FirearmUseDamageChance (what a failed roll does)
--   floor   a zombie lying on the floor at 3 tiles (the game's crawler flag) against a standing one
--   aimcal  where the shot line really runs: a lateral scan at several distances; the fitted line (centre per distance) places the zombies of the blocks after it (aimcal must come first; each block is its own thread in the suite, so the fit is repeated at the head of each: Pz.g2.calibrate)
--   cursor  the pointer's distance from the character (the aim point) against the hit share: a pistol at 3, 5, 7, 10 tiles, the pointer at 4 places
--   weather the pistol at 2 to 6 tiles under the natural weather and with wind, rain and fog at 0 (admin values)
--   gun1    the aim delay and the recoil delay per update (aim held from rest, then one shot), per gun at Aiming 0 and 10 (WPN-PROBE-GUN-1)
--   noise   the world sound of a shot per gun outdoors and in a room at FirearmNoiseMultiplier 1, 0.5, 2 (WPN-PROBE-GUN-3)
-- Run: as a block of a session suite, see tests/oracle/weapons/README.md ("Round two"); the blocks are chosen by Pz.g2.blocks / Pz.m1.blocks / the DP_* globals.
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local p = Pz.player()
local C = M.CENTRE
Pz.call(p, "setGodMod", true)
-- panic and stress are penalties of the chance that grow with the distance and zombies at the feet (and the gun's own noise) raise them to 20 and more within a few updates (the first sessions read 21 before every shot): a thread sets both to 0 at every update
Pz.spawn(function()
	while true do
		Pz.call(p:getStats(), "set", CharacterStat.PANIC, 0)
		Pz.call(p:getStats(), "set", CharacterStat.STRESS, 0)
		Pz.wait(1)
	end
end)
local G = Pz.g2 or { n = 20, blocks = { "share", "lateral", "line", "options", "floor" } }
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function try(f, ...) local ok, v = pcall(f, ...) if ok then return v end return "ERR:" .. S(v):sub(1, 100) end
local function has(list, x) for _, v in ipairs(list) do if v == x then return true end end return false end

local evs, parts, dmgs, hitchars = {}, {}, {}, 0
local win = { u0 = nil }
local function mark(name, extra) evs[#evs + 1] = name .. "@" .. (Pz.n() - (win.u0 or 0)) .. (extra or "") end
Events.OnWeaponSwing.Add(function(chr, weapon) if chr == p then mark("swing") end end)
Events.OnWeaponSwingHitPoint.Add(function(chr, weapon) if chr == p then mark("hitpoint", ":panic" .. S(Pz.call(p:getStats(), "get", CharacterStat.PANIC))) end end)
Events.OnHitZombie.Add(function(z, attacker, part, weapon) if attacker == p then mark("hitzombie", ":" .. S(part)) parts[#parts + 1] = S(part) end end)
pcall(function() Events.OnWeaponHitCharacter.Add(function(attacker, target, weapon, damage) if attacker == p then hitchars = hitchars + 1 dmgs[#dmgs + 1] = string.format("%.3f", damage or -1) mark("hitchar", ":" .. S(damage)) end end) end)
Events.OnZombieDead.Add(function(z) mark("zdead") end)

local function setOption(name, value)
	local ok = pcall(function() getSandboxOptions():set(name, value) getSandboxOptions():applySettings() end)
	local read = try(function() return getSandboxOptions():getOptionByName(name):getValue() end)
	Pz.log({ ev = "g2_option", name = name, asked = value, ok = ok, read = S(read) })
end
local function setAiming(level)
	pcall(function() p:setPerkLevelDebug(Perks.Aiming, level) end)
	Pz.log({ ev = "g2_skill", asked = level, aiming = Pz.call(p, "getPerkLevel", Perks.Aiming) })
end

local mouseX = 900     -- the pointer right of the player; its distance from the player in tiles is read after the aim (cursorTiles)
local function aim_east()
	Pz.mouse(mouseX, 360) Pz.key("ctrl", true) Pz.wait(20)
	-- the body turns to the pointer slowly: wait until the facing has stood still for 12 updates (at most 240)
	local lx, ly, still = nil, nil, 0
	for i = 1, 240 do
		local f = p:getForwardDirection()
		local x, y = f:getX(), f:getY()
		if lx and math.abs(x - lx) + math.abs(y - ly) < 0.0005 then still = still + 1 else still = 0 end
		lx, ly = x, y
		if still >= 12 then break end
		Pz.wait(1)
	end
end
local function settle() Pz.tpHold(C.x, C.y, 0, 45) Pz.wait(30) end
local function click() Pz.button(true) Pz.wait(4) Pz.button(false) end

local function load(g, name)
	pcall(function() g:setCurrentAmmoCount(g:getMaxAmmo()) end)
	pcall(function() g:setContainsClip(true) end)
	pcall(function() g:setRoundChambered(true) end)
	pcall(function() g:setSpentRoundCount(0) end)
	pcall(function() g:setSpentRoundChambered(false) end)
	pcall(function() g:setJammed(false) end)
	pcall(function() g:setCondition(g:getConditionMax()) end)
end
local function gunState(g)
	local function f(n) return S(try(function() return g[n](g) end)) end
	return f("getCurrentAmmoCount") .. "/" .. f("isRoundChambered") .. "/" .. f("getSpentRoundCount") .. "/" .. f("isJammed") .. "/" .. f("getCondition")
end

local gun, gunName = nil, nil
local function equipGun(name)
	pcall(function() p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) p:getInventory():clear() end)
	Pz.wait(3)
	local g = instanceItem(name)
	p:getInventory():AddItem(g)
	p:setPrimaryHandItem(g)
	local both = try(function() return g:isRequiresEquippedBothHands() end) == true or try(function() return g:isTwoHandWeapon() end) == true
	if both then p:setSecondaryHandItem(g) end
	load(g, name)
	gun, gunName = g, name
	local function f(n) return S(try(function() return g[n](g) end)) end
	Pz.log({ ev = "g2_gun", name = name, maxRange = f("getMaxRange"), minRange = f("getMinRange"), hitChance = f("getHitChance"), minDamage = f("getMinDamage"), maxDamage = f("getMaxDamage"),
		aimingTime = f("getAimingTime"), recoilDelay = f("getRecoilDelay"), projectiles = f("getProjectileCount"), spread = f("getProjectileSpread"), maxHit = f("getMaxHitCount"),
		minSight = f("getMinSightRange"), maxSight = f("getMaxSightRange"), piercing = f("isPiercingBullets"), rackAfterShoot = f("isRackAfterShoot"), crit = f("getCritDmgMultiplier"),
		critChance = f("getCriticalChance"), state = gunState(g), both = both })
	Pz.wait(40)
	return g
end

-- a zombie at `dist` tiles along the aim line and `lat` tiles to the left of it; the spawn lands at a random point of its square, so the position is set again
local aimF = { x = 1, y = 0 }
local line = Pz.g2line or {}     -- the shot line's lateral offset from the body's forward line: a + b x distance (fitted by the aimcal block, kept in Pz.g2line for the blocks after it; 0 until then)
local function readAim() local f = p:getForwardDirection() aimF = { x = f:getX(), y = f:getY() } end
local centreAt
local function centreAtLine(d) return centreAt(line, d) end
local function zombieAt(dist, lat, floor, raw)
	if not raw then lat = lat + centreAtLine(dist) end
	local x, y = p:getX() + dist * aimF.x - lat * aimF.y, p:getY() + dist * aimF.y + lat * aimF.x
	local z = Pz.addZombie(x, y, 0, "Generic01", floor)
	if not z then return nil end
	for _, n in ipairs({ "setX", "setLx", "setNextX", "setLastX" }) do Pz.call(z, n, x) end
	for _, n in ipairs({ "setY", "setLy", "setNextY", "setLastY" }) do Pz.call(z, n, y) end
	Pz.call(z, "setCanWalk", false) Pz.call(z, "setUseless", true) Pz.call(z, "setHealth", 1000)
	Pz.call(z, "setForwardDirection", Vector2.new(-aimF.x, -aimF.y))
	return z
end
local function where(z)
	local dx, dy = z:getX() - p:getX(), z:getY() - p:getY()
	return dx * aimF.x + dy * aimF.y, -dx * aimF.y + dy * aimF.x
end

-- wait until the gun can shoot again: aim delay and recoil delay at 0 (the getters of the character), at most `cap` updates
local function ready(cap)
	local n = 0
	while n < cap do
		local a, r = Pz.call(p, "getAimingDelay"), Pz.call(p, "getRecoilDelay")
		if (a == nil or a <= 0) and (r == nil or r <= 0) and n >= 8 then break end
		Pz.wait(1) n = n + 1
	end
	return n
end

local shotNo = 0
-- one shot at the zombies in `zs` (a list); the first is the one the record is about
local function shot(tag, zs, extra)
	shotNo = shotNo + 1
	load(gun, gunName)
	Pz.call(p:getStats(), "set", CharacterStat.ENDURANCE, 1.0)
	-- panic and stress (and tiredness) are penalties of the chance that grow with the distance, and zombies at the feet raise them over a long run: read what they had become, then set them to 0
	local prePanic, preStress = Pz.call(p:getStats(), "get", CharacterStat.PANIC), Pz.call(p:getStats(), "get", CharacterStat.STRESS)
	Pz.call(p:getStats(), "set", CharacterStat.PANIC, 0)
	Pz.call(p:getStats(), "set", CharacterStat.STRESS, 0)
	pcall(function() p:getStats():set(CharacterStat.FATIGUE, 0) end)
	local waited = ready(200)
	local rec = {}
	for i, z in ipairs(zs) do
		local d, l = where(z)
		rec[#rec + 1] = string.format("%.3f,%.3f,%d", d, l, Pz.call(z, "isOnFloor") and 1 or 0)
	end
	local h0 = {}
	for i, z in ipairs(zs) do h0[i] = z:getHealth() end
	local ad, rd = Pz.call(p, "getAimingDelay"), Pz.call(p, "getRecoilDelay")
	local before = gunState(gun)
	evs, parts, dmgs, hitchars = {}, {}, {}, 0
	win.u0 = Pz.n()
	click()
	local seen = nil
	for i = 1, 70 do
		for _, e in ipairs(evs) do if e:find("^hitpoint") then seen = seen or i end end
		if seen and i - seen >= 10 then break end
		Pz.wait(1)
	end
	local lost = {}
	for i, z in ipairs(zs) do lost[i] = string.format("%.4f", h0[i] - z:getHealth()) end
	local r = { ev = "g2_shot", tag = tag, gun = gunName, n = shotNo, zs = table.concat(rec, ";"), lost = table.concat(lost, ","), nHit = hitchars, dmg = table.concat(dmgs, ","),
		parts = table.concat(parts, ","), events = table.concat(evs, " "), aimDelay = ad, recoil = rd, readyWait = waited, prePanic = prePanic, preStress = preStress,
		wind = Pz.call(getClimateManager(), "getWindIntensity"), rain = Pz.call(getClimateManager(), "getRainIntensity"), fog = Pz.call(getClimateManager(), "getFogIntensity"), before = before, after = gunState(gun),
		clipPress = Pz.call(p, "getCurrentStateName") }
	for k, v in pairs(extra or {}) do r[k] = v end
	Pz.log(r)
	win.u0 = nil
	return hitchars
end

local function removeAll(zs) for _, z in ipairs(zs) do M.removeZombie(z) end Pz.track({}) end

-- the distances of a cell row, per gun (the finer steps where the pistol's hits end)
local DIST = {
	["Base.Pistol"] = { 1, 2, 3, 4, 5, 6, 8, 10, 12, 15 },
	["Base.HuntingRifle"] = { 1, 3, 5, 7, 9, 11, 13, 15 },
	["Base.Shotgun"] = { 1, 3, 5, 7, 9, 11, 13 },
}
local function distances(g) return DIST[gunName] or { 1, 3, 6, 10, 15 } end

local function shareBlock(name, level, n)
	settle() setAiming(level) setOption("FirearmUseDamageChance", 1)
	local g = equipGun(name)
	aim_east() readAim()
	Pz.log({ ev = "g2_aim", fx = aimF.x, fy = aimF.y })
	for _, d in ipairs(distances(g)) do
		for i = 1, n do
			local z = zombieAt(d, 0)
			if z then
				Pz.track({ z })
				Pz.wait(3)
				shot("share.A" .. level .. ".d" .. d, { z }, { aiming = level, dist = d, rep = i })
				removeAll({ z })
				Pz.wait(2)
			end
		end
	end
	Pz.key("ctrl", false)
end

local function lateralBlock(n)
	settle() setAiming(5) setOption("FirearmUseDamageChance", 1)
	equipGun("Base.Pistol")
	aim_east() readAim()
	for _, d in ipairs({ 2, 3 }) do
		for _, lat in ipairs({ -0.8, -0.6, -0.5, -0.4, -0.3, -0.2, -0.1, 0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.8 }) do
			for i = 1, n do
				local z = zombieAt(d, lat)
				if z then
					Pz.track({ z }) Pz.wait(3)
					shot("lateral.d" .. d .. ".l" .. lat, { z }, { aiming = 5, dist = d, lat = lat, rep = i })
					removeAll({ z }) Pz.wait(2)
				end
			end
		end
	end
	Pz.key("ctrl", false)
end

local function lineBlock(n)
	settle() setAiming(5) setOption("FirearmUseDamageChance", 1)
	for _, name in ipairs({ "Base.Pistol", "Base.Shotgun" }) do
		equipGun(name) aim_east() readAim()
		for i = 1, n do
			local a, b = zombieAt(2.5, 0), zombieAt(5, 0)
			if a and b then
				Pz.track({ a, b }) Pz.wait(3)
				shot("line.near2.5.far5", { a, b }, { aiming = 5, rep = i })
				removeAll({ a, b }) Pz.wait(2)
			end
		end
		Pz.key("ctrl", false)
	end
end

local function optionsBlock(n)
	-- the pistol at Aiming 0 at 3 tiles hits 57 percent: a failed roll (option 1 no hit, 2 a hit with the damage ignored, 3 every failed roll a hit with the damage ignored)
	settle() setAiming(0)
	for _, opt in ipairs({ 1, 2, 3 }) do
		setOption("FirearmUseDamageChance", opt)
		equipGun("Base.Pistol") aim_east() readAim()
		for i = 1, n do
			local z = zombieAt(3, 0)
			if z then
				Pz.track({ z }) Pz.wait(3)
				shot("options.opt" .. opt, { z }, { aiming = 0, option = opt, rep = i })
				removeAll({ z }) Pz.wait(2)
			end
		end
		Pz.key("ctrl", false)
	end
	setOption("FirearmUseDamageChance", 1)
end

local function floorBlock(n)
	settle() setAiming(5) setOption("FirearmUseDamageChance", 1)
	equipGun("Base.Pistol") aim_east() readAim()
	for _, floor in ipairs({ false, true }) do
		for i = 1, n do
			local z = zombieAt(3, 0, floor)
			if z then
				if floor then Pz.call(z, "setOnFloor", true) Pz.call(z, "setKnockedDown", true) end
				Pz.track({ z }) Pz.wait(8)
				shot("floor." .. (floor and "lying" or "standing"), { z }, { aiming = 5, lying = floor, rep = i })
				removeAll({ z }) Pz.wait(2)
			end
		end
	end
	Pz.key("ctrl", false)
end

-- aimcal: where the shot line really runs. A lateral scan (both sides of the body's forward line) at several distances with a gun that hits surely there (a pistol at Aiming 10 close,
-- a rifle at Aiming 10 farther); the lateral offsets that were hit give the line's centre at each distance, a least-squares line `a + b x d` is fitted and used by every later block.
local function scan(name, level, dists, lats, reps)
	settle() setAiming(level) setOption("FirearmUseDamageChance", 1)
	equipGun(name) aim_east() readAim()
	Pz.log({ ev = "g2_aim", fx = aimF.x, fy = aimF.y, mouseX = mouseX })
	local pts = {}
	for _, d in ipairs(dists) do
		local hitLats = {}
		for _, lat in ipairs(lats) do
			local n = 0
			for i = 1, reps do
				local z = zombieAt(d, lat, false, true)
				if z then
					Pz.track({ z }) Pz.wait(3)
					n = n + shot("aimcal." .. name .. ".d" .. d, { z }, { aiming = level, dist = d, lat = lat, rep = i, raw = true })
					removeAll({ z }) Pz.wait(2)
				end
			end
			if n > 0 then hitLats[#hitLats + 1] = lat end
		end
		if #hitLats > 0 then
			local lo, hi = hitLats[1], hitLats[#hitLats]
			pts[#pts + 1] = { d = d, c = (lo + hi) / 2, w = hi - lo }
			Pz.log({ ev = "g2_aimcal", gun = name, dist = d, lo = lo, hi = hi, centre = (lo + hi) / 2, width = hi - lo, hits = table.concat(hitLats, ",") })
		else
			Pz.log({ ev = "g2_aimcal", gun = name, dist = d, hits = "none" })
		end
	end
	Pz.key("ctrl", false)
	return pts
end
-- the shot line's centre at a distance: the scan's centres joined by straight pieces (beyond the ends the last piece's slope); the scan found the band the target query hits is not a fixed width and not symmetric
centreAt = function(pts, d)
	if #pts == 0 then return 0 end
	if #pts == 1 then return pts[1].c end
	table.sort(pts, function(x, y) return x.d < y.d end)
	local i = 1
	while i < #pts - 1 and d > pts[i + 1].d do i = i + 1 end
	local q, r = pts[i], pts[i + 1]
	return q.c + (r.c - q.c) * (d - q.d) / (r.d - q.d)
end
local function steps(lo, hi, st) local t, v = {}, lo while v <= hi + 1e-9 do t[#t + 1] = math.floor(v * 100 + 0.5) / 100 v = v + st end return t end
local function aimcalBlock(n)
	local pts = scan("Base.Pistol", 10, { 1, 2, 3, 4, 5, 6 }, steps(-3.0, 1.0, 0.25), 2)
	local pts2 = scan("Base.HuntingRifle", 10, { 8, 10 }, steps(-4.0, 1.5, 0.5), 2)
	for _, q in ipairs(pts2) do pts[#pts + 1] = q end
	table.sort(pts, function(x, y) return x.d < y.d end)
	Pz.g2line = pts
	line = pts
	local list = {}
	for _, q in ipairs(pts) do list[#list + 1] = string.format("%g:%.3f", q.d, q.c) end
	Pz.log({ ev = "g2_line", points = table.concat(list, " "), mouseX = mouseX })
end

-- cursor: the pointer's distance from the character (the aim point) against the hit share: a pistol at 3, 5, 7, 10 tiles with the pointer at x = 800, 900, 1100, 1270 of the 1280 wide window
local function cursorBlock(n)
	for _, mx in ipairs({ 800, 900, 1100, 1270 }) do
		mouseX = mx
		settle() setAiming(5) setOption("FirearmUseDamageChance", 1)
		equipGun("Base.Pistol") aim_east() readAim()
		Pz.log({ ev = "g2_cursor", mouseX = mx, fx = aimF.x, fy = aimF.y })
		for _, d in ipairs({ 2, 3, 4, 5, 7, 10 }) do
			for i = 1, n do
				local z = zombieAt(d, 0)
				if z then
					Pz.track({ z }) Pz.wait(3)
					shot("cursor.x" .. mx .. ".d" .. d, { z }, { aiming = 5, dist = d, mouseX = mx, rep = i })
					removeAll({ z }) Pz.wait(2)
				end
			end
		end
		Pz.key("ctrl", false)
	end
	mouseX = 900
end

-- weather: the chance has wind, rain and fog penalties that grow with the distance (WF8): the pistol at Aiming 0 at 2 to 6 tiles under the natural weather of the run and with wind, rain and fog set to 0 by the admin values, and with the sandbox option for the weather multiplier read
local function adminCalm(on)
	for _, name in ipairs({ "FLOAT_WIND_INTENSITY", "FLOAT_PRECIPITATION_INTENSITY", "FLOAT_FOG_INTENSITY" }) do
		pcall(function()
			local f = getClimateManager():getClimateFloat(ClimateManager[name])
			f:setEnableAdmin(on)
			if on then f:setAdminValue(0) end
		end)
	end
end
local function weatherBlock(n)
	setOption("FirearmUseDamageChance", 1)
	for _, calm in ipairs({ false, true }) do
		adminCalm(calm)
		Pz.wait(60)
		local cm = getClimateManager()
		Pz.log({ ev = "g2_weather", calm = calm, wind = Pz.call(cm, "getWindIntensity"), rain = Pz.call(cm, "getRainIntensity"), fog = Pz.call(cm, "getFogIntensity"), night = Pz.call(cm, "getNightStrength"),
			light = Pz.call(cm, "getDayLightStrength"), temperature = Pz.call(cm, "getTemperature"), weatherOption = S(try(function() return getSandboxOptions():getOptionByName("FirearmWeatherMultiplier"):getValue() end)) })
		settle() setAiming(0)
		equipGun("Base.Pistol") aim_east() readAim()
		for _, d in ipairs({ 2, 3, 3.5, 4, 5, 6 }) do
			for i = 1, n do
				local z = zombieAt(d, 0)
				if z then
					Pz.track({ z }) Pz.wait(3)
					shot("weather." .. (calm and "calm" or "natural") .. ".d" .. d, { z }, { aiming = 0, dist = d, calm = calm, rep = i })
					removeAll({ z }) Pz.wait(2)
				end
			end
		end
		Pz.key("ctrl", false)
	end
	adminCalm(false)
end

-- cursor2: the line from the character to the point of the world under the pointer (not the body's facing), the pistol at Aiming 5 at 2, 3, 4, 5, 7, 10 tiles along it; the pointer's distance is logged
local function cursor2Block(n)
	for _, mx in ipairs({ 800, 900, 1100, 1270 }) do
		mouseX = mx
		settle() setAiming(5) setOption("FirearmUseDamageChance", 1)
		equipGun("Base.Pistol") aim_east()
		local okw, wx, wy = pcall(function() return ISCoordConversion.ToWorld(mx, 360, 0) end)
		local f = p:getForwardDirection()
		if okw and wx then
			local dx, dy = wx - p:getX(), wy - p:getY()
			local len = math.sqrt(dx * dx + dy * dy)
			aimF = { x = dx / len, y = dy / len }
			Pz.log({ ev = "g2_cursor2", mouseX = mx, pointerTiles = len, line = string.format("%.4f,%.4f", aimF.x, aimF.y), body = string.format("%.4f,%.4f", f:getX(), f:getY()) })
		else
			readAim()
			Pz.log({ ev = "g2_cursor2", mouseX = mx, err = S(wx) })
		end
		for _, d in ipairs({ 2, 3, 4, 5, 7, 10 }) do
			for i = 1, n do
				local z = zombieAt(d, 0)
				if z then
					Pz.track({ z }) Pz.wait(3)
					shot("cursor2.x" .. mx .. ".d" .. d, { z }, { aiming = 5, dist = d, mouseX = mx, rep = i })
					removeAll({ z }) Pz.wait(2)
				end
			end
		end
		Pz.key("ctrl", false)
	end
	mouseX = 900
end

-- gun1: the aim delay and the recoil delay per update: the aim key held from rest (100 updates), then one shot at a zombie at 3 tiles and 100 updates after it; per gun and Aiming level
local function gun1Block(n)
	setOption("FirearmUseDamageChance", 1)
	for _, name in ipairs({ "Base.Pistol", "Base.Revolver", "Base.HuntingRifle", "Base.Shotgun" }) do
		for _, level in ipairs({ 0, 10 }) do
			settle() setAiming(level)
			equipGun(name)
			for rep = 1, n do
				Pz.key("ctrl", false) Pz.wait(60)
				Pz.mouse(900, 360) Pz.key("ctrl", true)
				local ad, rd = {}, {}
				for i = 1, 100 do
					ad[#ad + 1] = string.format("%.3f", Pz.call(p, "getAimingDelay") or -1)
					rd[#rd + 1] = string.format("%.2f", Pz.call(p, "getRecoilDelay") or -1)
					Pz.wait(1)
				end
				Pz.log({ ev = "g1_aim", gun = name, level = level, rep = rep, aim = table.concat(ad, ","), recoil = table.concat(rd, ",") })
				readAim()
				local z = zombieAt(3, 0)
				if z then Pz.track({ z }) Pz.wait(3) end
				load(gun, gunName)
				evs, parts, dmgs, hitchars = {}, {}, {}, 0
				win.u0 = Pz.n()
				click()
				local ad2, rd2 = {}, {}
				for i = 1, 100 do
					ad2[#ad2 + 1] = string.format("%.3f", Pz.call(p, "getAimingDelay") or -1)
					rd2[#rd2 + 1] = string.format("%.2f", Pz.call(p, "getRecoilDelay") or -1)
					Pz.wait(1)
				end
				Pz.log({ ev = "g1_shot", gun = name, level = level, rep = rep, aim = table.concat(ad2, ","), recoil = table.concat(rd2, ","), events = table.concat(evs, " "), hit = hitchars,
					singleShootSpeed = Pz.call(p, "getVariableFloat", "singleShootSpeed", -999) })
				win.u0 = nil
				if z then removeAll({ z }) end
			end
			Pz.key("ctrl", false)
		end
	end
end

-- noise: the world sound of a shot (radius and volume) per gun, outdoors and in a room, at FirearmNoiseMultiplier 0.5, 1 and 2
local sounds = {}
Events.OnWorldSound.Add(function(x, y, z, radius, volume, source) sounds[#sounds + 1] = string.format("%.2f/%.2f", radius, volume) end)
local function indoorSquare()
	local cx, cy = math.floor(C.x), math.floor(C.y)
	local best
	for r = 0, 60 do
		for dx = -r, r do for dy = -r, r do
			if math.max(math.abs(dx), math.abs(dy)) == r then
				local sq = getCell():getGridSquare(cx + dx, cy + dy, 0)
				local room = nil
				pcall(function() room = sq and sq:getRoom() end)
				if sq and room and sq:isFree(false) then
					-- a room square with room to aim: the squares round it free
					local ok = true
					for _, d in ipairs({ { 1, 0 }, { -1, 0 }, { 0, 1 }, { 0, -1 } }) do
						local s = getCell():getGridSquare(sq:getX() + d[1], sq:getY() + d[2], 0)
						if not s or not s:isFree(false) then ok = false end
					end
					if ok then return sq end
				end
			end
		end end
	end
end
local function noiseBlock(n)
	setOption("FirearmUseDamageChance", 1)
	local indoor = indoorSquare()
	Pz.log({ ev = "g3_indoor", square = indoor and (indoor:getX() .. "," .. indoor:getY()) or "none" })
	local function cell(place, mult, name)
		if place == "outdoors" then settle()
		elseif indoor then Pz.tpHold(indoor:getX() + 0.5, indoor:getY() + 0.5, 0, 60, 4) Pz.wait(40)
		else return end
		equipGun(name) aim_east() readAim()
		for rep = 1, n do
			sounds = {}
			load(gun, gunName)
			ready(200)
			evs, parts, dmgs, hitchars = {}, {}, {}, 0
			win.u0 = Pz.n()
			click() Pz.wait(30)
			Pz.log({ ev = "g3_noise", place = place, mult = mult, gun = name, rep = rep, sounds = table.concat(sounds, " "), outside = S(Pz.call(p, "isOutside")), events = table.concat(evs, " ") })
			win.u0 = nil
		end
		Pz.key("ctrl", false)
	end
	for _, place in ipairs({ "outdoors", "indoors" }) do
		for _, mult in ipairs({ 1, 0.5, 2 }) do
			setOption("FirearmNoiseMultiplier", mult)
			for _, name in ipairs({ "Base.Pistol", "Base.Revolver", "Base.HuntingRifle", "Base.Shotgun", "Base.AssaultRifle" }) do cell(place, mult, name) end
		end
	end
	setOption("FirearmNoiseMultiplier", 1)
end

local function runBlock(b)
	Pz.log({ ev = "g2_block", name = b, n = G.n })
	if b == "share" then
		for _, spec in ipairs(G.cells or { { "Base.Pistol", 0 }, { "Base.Pistol", 10 }, { "Base.HuntingRifle", 0 }, { "Base.HuntingRifle", 10 }, { "Base.Shotgun", 5 } }) do
			shareBlock(spec[1], spec[2], G.n)
		end
	elseif b == "lateral" then lateralBlock(math.max(4, math.floor(G.n / 3)))
	elseif b == "line" then lineBlock(math.max(6, math.floor(G.n / 2)))
	elseif b == "options" then optionsBlock(math.max(10, math.floor(G.n / 2)))
	elseif b == "floor" then floorBlock(math.max(8, math.floor(G.n / 2)))
	elseif b == "aimcal" then aimcalBlock(G.n)
	elseif b == "cursor" then cursorBlock(math.max(10, math.floor(G.n / 2)))
	elseif b == "weather" then weatherBlock(math.max(20, G.n))
	elseif b == "cursor2" then cursor2Block(math.max(10, math.floor(G.n / 2)))
	elseif b == "gun1" then gun1Block(2)
	elseif b == "noise" then noiseBlock(2)
	end
end
for _, b in ipairs(G.blocks) do runBlock(b) end
Pz.key("ctrl", false)
if not Pz.suite then Pz.done() end
