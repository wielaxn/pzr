-- Client motion script (spec/render/models-materials.md, rules MM20 to MM30): the face of the stock player with and without make-up, in a paused world.
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --debug --label makeup \
--       --script tests/oracle/appearance/probes/makeup_face.lua
-- The world is paused (game speed 0) and the camera is at the largest zoom-in, the player faces the camera (south-east) or the east; the lighting is switched
-- off by the debug option (the colour of a pixel is the texel times the model tint, no light), the interface is hidden. For each state the make-up items worn are
-- changed through the Lua API (setWornItem at the item's own location), the model is given a few frames to rebuild, and the frame is grabbed
-- (shots/<name>.png). With the player hidden through the API the same frame gives the mask of the character. Rows: ev "state" (the items worn, the order of the
-- worn list), ev "env" (zoom, window, sex, position). Never touches ~/Zomboid.
local M = Pz.lib("lib.lua")
M.quiet(true)
local p = Pz.player()
local core = getCore()
local C = M.CENTRE
local FRAMES_AFTER_CHANGE = 20

local function hideUi()
	local ok, ui = pcall(UIManager.getUI)
	if ok and ui then for i = 0, ui:size() - 1 do pcall(function() ui:get(i):setVisible(false) end) end end
	pcall(function() UIManager.setVisibleAllUI(false) end)
	pcall(function() p:setShowTag(false) p:setShowAdminTag(false) end)
	pcall(function() core:setShowYourUsername(false) end)
end

local function setSpeed(n) pcall(function() UIManager.getSpeedControls():SetCurrentGameSpeed(n) end) end
local function readAck()
	local r = getFileReader("pzr_motion_keys_ack.txt", false)
	if not r then return 0 end
	local line = r:readLine() r:close()
	return tonumber(line) or 0
end
local reqSeq = 900000
local function hidePlayer(hidden)
	pcall(function() p:setGhostMode(hidden) end)
	pcall(function() p:setInvisible(hidden) end)
	pcall(function() p:setAlphaAndTarget(hidden and 0.0 or 1.0) end)
	pcall(function() p:setAlphaAndTarget(0, hidden and 0.0 or 1.0) end)
end

-- the items worn: instance and wear at the item's location; take off what a state no longer lists
local worn = {}
local function takeOffAll()
	for _, it in pairs(worn) do pcall(function() p:removeWornItem(it) end) end
	worn = {}
end
local function wear(types)
	for _, t in ipairs(types) do
		local it = instanceItem("Base." .. t)
		p:setWornItem(it:getBodyLocation(), it)
		worn[#worn + 1] = it
	end
end
local function wornOrder()
	local out, list = {}, p:getWornItems()
	for i = 0, list:size() - 1 do
		local item = list:getItemByIndex(i)
		out[#out + 1] = item and tostring(item:getType()) or "?"
	end
	return table.concat(out, ">")
end

-- the paused world does not resume the script's coroutine: the states run from the paused tick event, one job at a time:
-- apply the state, give the model FRAMES_AFTER_CHANGE frames to rebuild its texture, ask for the picture, wait for the runner's answer
local jobs, queue, cur, phase, wait, askedSeq = {}, nil, nil, nil, 0, 0
local function state(prefix, name, types, pre, hidden, strategy)
	jobs[#jobs + 1] = { name = prefix .. name, types = types, pre = pre, hidden = hidden, strategy = strategy }
end
local function apply(job)
	takeOffAll()
	hidePlayer(job.hidden and true or false)
	wear(job.types)
	if job.pre then job.pre() end
	local st = job.strategy or "next"
	if st == "next" or st == "run6" or st == "run30" then Pz.call(p, "resetModelNextFrame") end
	if st == "reset" or st == "reset_check" then Pz.call(p, "resetModel") end
	if st == "reset_check" then
		local ok, err = pcall(function() p:checkUpdateModelTextures(true) end)
		Pz.log({ ev = "check_update", ok = ok, err = tostring(err) })
		pcall(function() p:postUpdateModelTextures() end)
	end
	Pz.log({ ev = "state", name = job.name, items = table.concat(job.types, "+"), order = wornOrder(), hidden = job.hidden and true or false })
end
Events.OnTickEvenPaused.Add(function()
	if not queue then return end
	if not cur then
		cur = table.remove(queue, 1)
		if not cur then queue = nil setSpeed(1) return end
		local ok, err = pcall(apply, cur)
		if not ok then Pz.log({ ev = "apply_error", name = cur.name, err = tostring(err) }) end
		phase, wait = "settle", FRAMES_AFTER_CHANGE
		if cur.strategy == "run6" or cur.strategy == "run30" then
			setSpeed(1)
			phase, wait = "running", (cur.strategy == "run6") and 6 or 30
		end
	elseif phase == "running" then
		wait = wait - 1
		if wait <= 0 then setSpeed(0) phase, wait = "settle", FRAMES_AFTER_CHANGE end
	elseif phase == "settle" then
		wait = wait - 1
		if wait <= 0 then
			reqSeq = reqSeq + 1
			askedSeq = reqSeq
			local w = getFileWriter("pzr_motion_keys.txt", true, true)
			if w then w:write(askedSeq .. "|shot|mk_" .. cur.name .. "\n") w:close() end
			phase = "ack"
		end
	elseif readAck() >= askedSeq then
		cur = nil
	end
end)
local function runJobs()
	queue, jobs = jobs, {}
	setSpeed(0)
	while queue do coroutine.yield() end
	hidePlayer(false)
	Pz.wait(30)
end

-- all the make-up items of the stock: one state each
local FULLFACE = { "MakeUp_CamoFullFace1", "MakeUp_CamoFullFace2", "MakeUp_BraveHeart", "MakeUp_ClownFace1", "MakeUp_ClownFace2", "MakeUp_SkullFace1", "MakeUp_SkullFace2" }
local EYES = { "MakeUp_Crow", "MakeUp_RedStripes1", "MakeUp_RedStripes2", "MakeUp_CamoEyes1", "MakeUp_CamoEyes2", "MakeUp_CamoStripes", "MakeUp_Football" }
local SHADOW = { "MakeUp_EyesShadowWhite", "MakeUp_EyesShadowLightBlue", "MakeUp_EyesShadowBlue", "MakeUp_EyesShadowRed", "MakeUp_EyesShadowPink", "MakeUp_EyesShadowGreen", "MakeUp_EyesShadowYellow" }
local LIPS = { "MakeUp_LipsRed", "MakeUp_LipsLightBlue", "MakeUp_LipsBlue", "MakeUp_LipsBlack", "MakeUp_LipsGreen", "MakeUp_LipsPink" }

local function short(t) return (t:gsub("^MakeUp_", "")) end

local function singles(prefix)
	for _, group in ipairs({ FULLFACE, EYES, SHADOW, LIPS }) do
		for _, t in ipairs(group) do state(prefix, short(t), { t }) end
	end
end

-- the setup: the open field, noon, no light, the largest zoom-in, no interface
Pz.tpHold(C.x, C.y, 0, 60)
Pz.wait(60)
M.holdHour(12)
pcall(function() getDebugOptions():setBoolean("FBORenderChunk.NoLighting", true) end)
pcall(function() getDebugOptions():setBoolean("FBORenderChunk.RenderVisionPolygon", false) end)
hideUi()
core:setOptionZoomLevels2x("25;50;75;100;125;150;175;200;250")
core:zoomLevelsChanged()
Pz.wait(30)
for _ = 1, 12 do core:doZoomScroll(0, -1) Pz.wait(2) end
Pz.wait(90)
local function env(tag)
	local hv = p:getHumanVisual()
	Pz.log({ ev = "env", tag = tag, zoom = core:getZoom(0), w = core:getScreenWidth(), h = core:getScreenHeight(), female = Pz.call(p, "isFemale"),
		x = p:getX(), y = p:getY(), body = Pz.call(p, "getAnimAngle"), skin = tostring(hv:getSkinTexture()),
		hair = tostring(hv:getHairModel()), beard = tostring(hv:getBeardModel()) })
end

local function facing(dx, dy, tag)
	takeOffAll()
	Pz.call(p, "setForwardDirection", Vector2.new(dx, dy))
	Pz.wait(120)
	env(tag)
	hideUi()
end

local hv = p:getHumanVisual()
local function headStain(blood, dirt)
	return function()
		pcall(function() hv:setBlood(BloodBodyPartType.Head, blood) hv:setDirt(BloodBodyPartType.Head, dirt) end)
	end
end
local function woundOn() pcall(function() hv:addBodyVisualFromItemType("Base.ZedDmg_BulletFace01") end) end
local function woundOff() pcall(function() hv:removeBodyVisualFromItemType("Base.ZedDmg_BulletFace01") end) end
local function plain() headStain(0.0, 0.0)() woundOff() end


facing(0.7071, 0.7071, "se")
state("se_", "base", {})
state("se_", "bg", {}, nil, true)
for _, st in ipairs({ "next", "reset", "reset_check", "run6", "run30" }) do
	state("se_", "clown_" .. st, { "MakeUp_ClownFace1" }, nil, false, st)
end
state("se_", "base2", {})
runJobs()
takeOffAll()
Pz.log({ ev = "done" })
Pz.done()
