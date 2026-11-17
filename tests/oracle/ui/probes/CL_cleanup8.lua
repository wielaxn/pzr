-- context: world
-- Cleanup measurements, part 8 (2026-11-15): the calls into the engine that one Escape press makes (and a second one), to find what the Escape menu's toggle asks of
-- the engine. Wraps the methods of `UIElement`, `Core` and the statics of `UIManager` with a log of name, the self element's type and the arguments' kinds.
local function strip(v) return (string.gsub(tostring(v), "@%x+", "")) end
local LOG = {}
local ON = false
local function show(v)
	local t = type(v)
	if t == "string" or t == "number" or t == "boolean" or t == "nil" then return tostring(v) end
	if t == "table" then return "table:" .. tostring(rawget(v, "Type")) end
	return strip(v)
end
local SKIP = { getX = true, getY = true, getWidth = true, getHeight = true, isVisible = true, getTable = true, getAbsoluteX = true, getAbsoluteY = true, getScaledWidth = true, getScaledHeight = true,
	getTextManager = true, getZoom = true, getOptionActiveController = true }
local function drawing(label) return string.find(label, "%.Draw") or string.find(label, "%.set[XYWH]") or string.find(label, "Scroll") or string.find(label, "Stencil") or string.find(label, "isMouseOver")
	or string.find(label, "getOptionFont") or string.find(label, "getScreen") or string.find(label, "setWidth") or string.find(label, "setHeight") end
local function wrapped(orig, label)
	if drawing(label) then return orig end
	return function(...)
		if ON and #LOG < 400 then
			local self = (select(1, ...))
			local kind = ""
			if type(self) == "userdata" then
				local ok, t = pcall(function() return self:getTable() end)
				kind = (ok and t and tostring(t.Type)) or ""
			end
			local args = {}
			for i = 2, select("#", ...) do args[#args + 1] = show((select(i, ...))) end
			LOG[#LOG + 1] = label .. "[" .. kind .. "](" .. table.concat(args, ",") .. ")"
		end
		return orig(...)
	end
end
local CLASSES = { UIElement = true, Core = true }
for cls, mt in pairs(__classmetatables) do
	local name = (string.gsub(string.gsub(tostring(cls), "^class ", ""), "^.*%.", ""))
	local idx = rawget(mt, "__index")
	if CLASSES[name] and type(idx) == "table" then
		local keys = {}
		for k, v in pairs(idx) do if type(v) == "function" and not SKIP[k] then keys[#keys + 1] = k end end
		for _, k in ipairs(keys) do idx[k] = wrapped(idx[k], name .. "." .. k) end
	end
end
for k, v in pairs(UIManager) do
	if type(v) == "function" and not SKIP[k] and k ~= "getUI" then UIManager[k] = wrapped(v, "UIManager." .. k) end
end
local function press(tag)
	LOG = {}
	ON = true
	P.key("Escape")
	P.wait(40)
	ON = false
	local rows = {}
	local seen = {}
	for _, line in ipairs(LOG) do
		if not seen[line] then seen[line] = 0 end
		seen[line] = seen[line] + 1
	end
	local order = {}
	for _, line in ipairs(LOG) do
		if seen[line] then order[#order + 1] = line .. (seen[line] > 1 and (" x" .. seen[line]) or "") seen[line] = nil end
	end
	P.emit("calls", { tag = tag, total = #LOG, rows = order })
end
P.wait(30)
press("first")
press("second")
P.emit("end", {})
