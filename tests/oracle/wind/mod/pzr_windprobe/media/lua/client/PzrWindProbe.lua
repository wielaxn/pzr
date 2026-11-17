-- pzr_windprobe, client half: a time series of the wind sway of the objects on watched squares (tests/oracle/wind/run_wind.py).
-- Input  <cachedir>/Lua/pzr_windprobe_cfg.txt, "|"-separated lines:
--   windfx|1/0                  set the client option "doWindSpriteEffects" once a player exists
--   every|N                     log every N-th update (default 2)
--   sq|label|x|y|z              a watched square; the row lists, for each object on it that has a wind effect, label, object index, the four corner shifts
-- Output <cachedir>/Lua/pzr_windprobe_out.txt, text lines:
--   H|...                       header: the option value and the number of watched squares
--   R|ms|tick|mult|windTickFinal|windIntensity|windAngleIntensity|label:idx:x1,y1,x2,y2;...
-- Public Lua API only. Everything runs inside pcall; a failure is printed once as "[pzr_windprobe] ..." and the console line says what.
local OUT, CFG = "pzr_windprobe_out.txt", "pzr_windprobe_cfg.txt"
local watched, every, windfx = {}, 2, nil
local tick, buf, started = 0, {}, false
local FLUSH_ROWS = 60
local failures = 0

local function say(msg) print("[pzr_windprobe] " .. msg) end

local function write(lines)
	local w = getFileWriter(OUT, true, true)
	if not w then say("no writer") return end
	w:write(table.concat(lines, "\n") .. "\n")
	w:close()
end

local function split(text, sep)
	local out = {}
	for piece in string.gmatch(text .. sep, "(.-)" .. sep:gsub("%p", "%%%0")) do out[#out + 1] = piece end
	return out
end

local function readConfig()
	local r = getFileReader(CFG, false)
	if not r then say("no config file") return end
	while true do
		local line = r:readLine()
		if not line then break end
		local f = split(line, "|")
		if f[1] == "windfx" then windfx = (f[2] == "1")
		elseif f[1] == "every" then every = tonumber(f[2]) or 2
		elseif f[1] == "sq" then watched[#watched + 1] = { label = f[2], x = tonumber(f[3]), y = tonumber(f[4]), z = tonumber(f[5]) } end
	end
	r:close()
end

local reported = false
local function field(fx, name)
	local ok, v = pcall(function() return fx[name] end)
	if ok and v ~= nil then return string.format("%.5f", v) end
	if not reported then
		reported = true
		say("field " .. name .. " not readable: ok=" .. tostring(ok) .. " value=" .. tostring(v) .. " object=" .. tostring(fx))
	end
	return "?"
end

local function sample()
	local parts = {}
	local cell = getCell()
	for _, w in ipairs(watched) do
		local sq = cell:getGridSquare(w.x, w.y, w.z)
		if sq then
			local objs = sq:getObjects()
			for i = 0, objs:size() - 1 do
				local ok, fx = pcall(function() return objs:get(i):getWindRenderEffects() end)
				if ok and fx then
					parts[#parts + 1] = w.label .. ":" .. i .. ":" .. field(fx, "x1") .. "," .. field(fx, "y1") .. "," .. field(fx, "x2") .. "," .. field(fx, "y2")
				end
			end
		end
	end
	local cm = getClimateManager()
	local gtf = -1
	pcall(function() gtf = ClimateManager.getWindTickFinal() end)
	buf[#buf + 1] = string.format("R|%s|%d|%.3f|%.5f|%.4f|%.3f|%s", tostring(getTimestampMs()), tick, getGameTime():getMultiplier(), gtf,
		cm:getWindIntensity(), cm:getWindAngleIntensity(), table.concat(parts, ";"))
	if #buf >= FLUSH_ROWS then write(buf) buf = {} end
end

local function start()
	readConfig()
	if windfx ~= nil then getCore():setOptionDoWindSpriteEffects(windfx) end
	write({ "H|option=" .. tostring(getCore():getOptionDoWindSpriteEffects()) .. "|watched=" .. #watched .. "|every=" .. every })
	say("started, option " .. tostring(getCore():getOptionDoWindSpriteEffects()) .. ", watched " .. #watched)
	started = true
end

local function onTick()
	if not started then
		if getPlayer() and getCell() then
			local ok, err = pcall(start)
			if not ok then failures = failures + 1 if failures < 4 then say("start failed: " .. tostring(err)) end end
		end
		return
	end
	tick = tick + 1
	if tick % every == 0 then
		local ok, err = pcall(sample)
		if not ok then failures = failures + 1 if failures < 4 then say("sample failed: " .. tostring(err)) end end
	end
end

Events.OnTick.Add(onTick)
say("loaded")
