-- pzr_autojoin: connects the stock client through the same call the Join button makes.
-- Config: <cachedir>/Lua/pzr_autojoin.txt with key=value lines: ip, port, user, password, server_password.
-- Progress goes to the console as "[pzr_autojoin] ..." lines; the capture runner greps them.
local cfg = nil
local state = "wait_menu"
local frame = 0
local stateFrame = 0

local function say(msg)
	print("[pzr_autojoin] f=" .. tostring(frame) .. " " .. msg)
end

local function readCfg()
	local r = getFileReader("pzr_autojoin.txt", false)
	if not r then return nil end
	local c = {}
	local line = r:readLine()
	while line do
		local k, v = line:match("^([%w_]+)=(.*)$")
		if k then c[k] = v end
		line = r:readLine()
	end
	r:close()
	if c.ip and c.port and c.user and c.password then return c end
	return nil
end

local function setState(s)
	say("state " .. state .. " -> " .. s)
	state = s
	stateFrame = frame
end

local function visible(p)
	return p and p.getIsVisible and p:getIsVisible()
end

-- Names of the main screen's visible panels (observed at run time, so a renamed screen shows up in the log).
local function visiblePanels()
	local names = {}
	local ms = MainScreen and MainScreen.instance
	if not ms then return names end
	for k, v in pairs(ms) do
		if type(v) == "table" and visible(v) then names[#names + 1] = tostring(k) end
	end
	table.sort(names)
	return names
end

local function step()
	frame = frame + 1
	if frame % 300 == 0 and state ~= "wait_menu" then
		say("state=" .. state .. " panels=" .. table.concat(visiblePanels(), ",") .. " isClient=" .. tostring(isClient()))
	end
	if state == "wait_menu" then
		if not (MainScreen and MainScreen.instance and ConnectToServer and ConnectToServer.instance and MainScreen.instance.bottomPanel) then return end
		if frame - stateFrame < 120 then return end
		cfg = readCfg()
		if not cfg then say("no usable pzr_autojoin.txt; idle") setState("idle") return end
		say("connect " .. cfg.ip .. ":" .. cfg.port .. " as " .. cfg.user)
		setState("connecting")
		ConnectToServer.instance:connect(MainScreen.instance.bottomPanel, "", cfg.user, cfg.password, cfg.ip, "", cfg.port,
			cfg.server_password or "", false, true, 1)
	end
end

-- The front-end render tick stops once the connect flow takes over (no Lua tick event fires on the new-character
-- screens), so those screens are advanced from outside by capture.py, which clicks their Next button.
Events.OnRenderTick.Add(step)

Events.OnConnectionStateChanged.Add(function(st)
	if state == "connecting" and tostring(st) == "Connected" then setState("connected") end
end)
Events.OnConnected.Add(function()
	say("event OnConnected")
	if state == "connecting" then setState("connected") end
end)
Events.OnConnectFailed.Add(function(message, detail)
	say("event OnConnectFailed " .. tostring(message) .. " | " .. tostring(detail))
end)
Events.OnDisconnect.Add(function(message, detail)
	say("event OnDisconnect " .. tostring(message) .. " | " .. tostring(detail))
end)
Events.OnConnectionStateChanged.Add(function(st, message, arg)
	say("event OnConnectionStateChanged " .. tostring(st) .. " | " .. tostring(message) .. " | " .. tostring(arg))
end)
Events.OnGameStart.Add(function() say("event OnGameStart isClient=" .. tostring(isClient())) setState("in_game") end)
Events.OnGameTimeLoaded.Add(function() say("event OnGameTimeLoaded") end)
Events.OnCreatePlayer.Add(function(i, p) say("event OnCreatePlayer " .. tostring(i)) end)
say("loaded")
