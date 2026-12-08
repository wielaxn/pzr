-- DANGER-PROBE-6 on the stock client (-debug, solo, god mode on so that nothing kills the player; the world is not paused because a paused world does not redraw the panels):
-- Pz.d6 = { mode, session }. Modes:
--   api       the method names of the moodle panel object, the moodles object and the health panel as the Lua sees them; the panel's slot data if the Lua can read it
--   moodles   four moodles set (Bleeding, Injured, Pain, Sick): shots at 240 updates, the slot order read from the panel's own fields if readable, the moodle levels; then
--             one bad moodle at levels 1 to 4 (Pain through the Pain statistic, Injured through part damage) with shots, and Food Eaten at 3 and 4 (health timer)
--   dead      the character killed by script (Dead moodle), and an infected one (Zombie moodle): shots
--   health    the health tab: the info window opened, every overlay on one part in turn (scratch, cut, bite, deep wound, stitched, bandaged, dirty bandage, bone, splint, glass,
--             bullet, infection), the bar at 100, 50, 10, 0 and the status text at the thresholds: shots and the panel's text where the Lua can read it
-- Rows: ev = d6_*. Shots: Pz.shot(name) -> <run>/shots/<name>.png.
local L = Pz.lib("crowd_lib.lua")
local M, p, C = L.M, L.p, L.C
local G = Pz.d6 or { mode = "api" }
local bd = p:getBodyDamage()
local function S(v) if v == nil then return "nil" end return tostring(v) end
local function methods(obj, tag)
	local out = {}
	local ok, num = pcall(function() return getNumClassFunctions(obj) end)
	if ok and num then
		for i = 0, num - 1 do
			local okf, f = pcall(function() return getClassFunction(obj, i) end)
			if okf and f then out[#out + 1] = S(f) end
		end
	end
	Pz.log({ ev = "d6_methods", tag = tag, n = #out, v = table.concat(out, " "):sub(1, 6000) })
end
local function moodleLevels()
	local m = p:getMoodles()
	local out = {}
	for _, n in ipairs({ "BLEEDING", "INJURED", "PAIN", "SICK", "FOODEATEN", "DEAD", "ZOMBIE", "ENDURANCE", "TIRED", "HUNGRY", "THIRST", "PANIC", "STRESS" }) do
		local t = MoodleType and MoodleType[n]
		if t then out[#out + 1] = n .. "=" .. S(Pz.call(m, "getMoodleLevel", t)) end
	end
	return table.concat(out, ",")
end
local function settle(n) Pz.wait(n or 120) end

-- NOT in god mode: a god-mode character's body is not updated and every moodle reads 0
L.world(false)
L.settle()
L.restoreBody()
Pz.log({ ev = "d6_start", mode = G.mode, session = G.session })
local ui = nil
pcall(function() ui = UIManager.getMoodleUI(0) end)
Pz.log({ ev = "d6_ui", has = S(ui) })

if G.mode == "api" then
	if ui then methods(ui, "MoodlesUI") end
	methods(p:getMoodles(), "Moodles")
	methods(bd, "BodyDamage")
	for _, f in ipairs({ "getX", "getY", "getWidth", "getHeight", "isVisible", "getNumUsed", "getSlot", "getSlots", "getMoodlesSize", "getIconSize" }) do
		if ui then Pz.log({ ev = "d6_try", f = f, v = S(Pz.call(ui, f)) }) end
	end
	Pz.shot("api_start")
elseif G.mode == "moodles" then
	-- four moodles: Bleeding (bleeding cuts), Injured (part damage), Pain (statistic), Sick (food sickness)
	local function four()
		for _, n in ipairs({ "Hand_L", "Hand_R", "ForeArm_L", "ForeArm_R" }) do
			local bp = bd:getBodyPart(BodyPartType[n])
			Pz.call(bp, "setCut", true) Pz.call(bp, "setBleedingTime", 40)
		end
		for i = 0, 16 do Pz.call(bd:getBodyPart(BodyPartType.FromIndex(i)), "SetHealth", 95) end
		Pz.call(bd:getBodyPart(BodyPartType.Torso_Upper), "setAdditionalPain", 60)
		Pz.call(p:getStats(), "set", CharacterStat.FOOD_SICKNESS, 60)
	end
	four()
	for k = 1, 8 do
		Pz.call(p:getStats(), "set", CharacterStat.FOOD_SICKNESS, 60)
		settle(40)
		Pz.log({ ev = "d6_levels", k = k, levels = moodleLevels(), ov = Pz.call(bd, "getOverallBodyHealth"), pain = Pz.call(p:getStats(), "get", CharacterStat.PAIN) })
	end
	Pz.log({ ev = "d6_levels", levels = moodleLevels() })
	if ui then
		for _, f in ipairs({ "getX", "getY", "getWidth", "getHeight" }) do Pz.log({ ev = "d6_try", f = f, v = S(Pz.call(ui, f)) }) end
	end
	-- the wiggle series: shots at the update the level changes and after
	Pz.shot("m4_" .. S(G.session) .. "_a")
	settle(60)
	Pz.shot("m4_" .. S(G.session) .. "_b")
	-- a wiggle: change Pain's level and take shots every 3 updates
	Pz.call(bd:getBodyPart(BodyPartType.Torso_Upper), "setAdditionalPain", 100)
	for k = 1, 6 do Pz.wait(3) Pz.shot(string.format("wig_%s_%d", S(G.session), k)) end
	Pz.log({ ev = "d6_levels", levels = moodleLevels() })
elseif G.mode == "levels" then
	-- one bad moodle (Pain) at levels 1 to 4 and the Food Eaten moodle at 3 and 4
	for lv, v in ipairs({ 15, 30, 60, 100 }) do
		Pz.call(bd:getBodyPart(BodyPartType.Torso_Upper), "setAdditionalPain", v)
		for k = 1, 3 do settle(45) end
		Pz.log({ ev = "d6_levels", want = lv, levels = moodleLevels() })
		Pz.shot("pain_lvl" .. lv)
	end
	Pz.call(bd:getBodyPart(BodyPartType.Torso_Upper), "setAdditionalPain", 0)
	settle(150)
	for _, t in ipairs({ 1500, 3300, 6000, 11000 }) do
		Pz.call(bd, "setHealthFromFoodTimer", t)
		settle(30)
		Pz.log({ ev = "d6_levels", foodtimer = t, levels = moodleLevels() })
		Pz.shot("food_" .. t)
	end
elseif G.mode == "health" then
	-- the info window's health tab: find the window and its views through the Lua, open the Health view, then wounds on several parts and overall health at several values
	local w
	pcall(function() w = getPlayerInfoPanel(0) end)
	Pz.log({ ev = "d6_info", window = S(w), panel = S(w and w.panel), views = S(w and w.panel and w.panel.viewList and #w.panel.viewList) })
	if w then
		pcall(function() w:setVisible(true) end)
		pcall(function() w:addToUIManager() end)
		pcall(function()
			for i, v in ipairs(w.panel.viewList) do Pz.log({ ev = "d6_view", i = i, name = S(v.name), view = S(v.view) }) end
		end)
		pcall(function() w.panel:activateView(getText("IGUI_PlayerStats_Health")) end)
		pcall(function() w.panel:activateView("Health") end)
		pcall(function() for i, v in ipairs(w.panel.viewList) do if tostring(v.name):lower():find("health") then w.panel:activateView(v.name) end end end)
	end
	settle(60)
	Pz.shot("health_open_100")
	-- overall health: every part at the same health h gives overall 100 - 5.05 (100 - h)
	for _, h in ipairs({ 99.9, 99, 97, 95, 92, 90, 87, 85 }) do
		for i = 0, 16 do Pz.call(bd:getBodyPart(BodyPartType.FromIndex(i)), "SetHealth", h) end
		settle(25)
		Pz.log({ ev = "d6_health", h = h, ov = Pz.call(bd, "getOverallBodyHealth") })
		Pz.shot(string.format("health_h%s", S(h):gsub("%.", "_")))
	end
	L.restoreBody()
	settle(40)
	-- wounds, one picture
	local function part(n) return bd:getBodyPart(BodyPartType[n]) end
	Pz.call(part("UpperArm_L"), "setScratched", true, false)
	Pz.call(part("Hand_R"), "setCut", true)
	Pz.call(part("Torso_Upper"), "SetBitten", true)
	Pz.call(part("ForeArm_R"), "generateDeepWound")
	Pz.call(part("Head"), "setBandaged", true, 5, false, "Bandage")
	Pz.call(part("Hand_L"), "setHaveGlass", true)
	Pz.call(part("UpperLeg_L"), "generateFracture", 30)
	settle(40)
	Pz.shot("health_wounds")
	Pz.log({ ev = "d6_wounds", ov = Pz.call(bd, "getOverallBodyHealth") })
	settle(200)
	Pz.shot("health_wounds_later")
elseif G.mode == "dead" then
	Pz.shot("alive")
	Pz.call(p, "Kill", nil)
	for _, k in ipairs({ 1, 30, 120, 240 }) do settle(k) Pz.log({ ev = "d6_levels", k = k, dead = Pz.call(p, "isDead") and true or false, levels = moodleLevels() }) Pz.shot("dead_" .. k) end
end
Pz.log({ ev = "d6_end" })
