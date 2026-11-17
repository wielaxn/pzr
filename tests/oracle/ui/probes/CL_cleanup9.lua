-- context: world
-- Cleanup measurements, part 9 (2026-11-15): what the hotbar's own update asks of the engine while the Escape menu is open (ours shows it again after the menu hid it; the
-- stock keeps it hidden). Wraps the methods of `UIElement`, `Core`, `IsoPlayer`, `IsoGameCharacter`, `ItemContainer` and the statics of `UIManager` and logs, while
-- `ISHotbar.update` runs, name, arguments and the first answer. Rows `hotbar_calls` (before and during the Escape menu).
local function strip(v) return (string.gsub(tostring(v), "@%x+", "")) end
local function show(v)
	local t = type(v)
	if t == "string" or t == "number" or t == "boolean" or t == "nil" then return tostring(v) end
	if t == "table" then return "table:" .. tostring(v.Type) end
	return strip(v)
end
local ON, LOG, SEEN = false, {}, {}
local function wrapped(orig, label)
	return function(...)
		local a = orig(...)
		if ON and #LOG < 300 then
			local args = {}
			for i = 2, select("#", ...) do args[#args + 1] = show((select(i, ...))) end
			local line = label .. "(" .. table.concat(args, ",") .. ") -> " .. show(a)
			if not SEEN[line] then SEEN[line] = true LOG[#LOG + 1] = line end
		end
		return a
	end
end
local CLASSES = { UIElement = true, Core = true, IsoPlayer = true, IsoGameCharacter = true, ItemContainer = true }
for cls, mt in pairs(__classmetatables) do
	local name = (string.gsub(string.gsub(tostring(cls), "^class ", ""), "^.*%.", ""))
	local idx = rawget(mt, "__index")
	if CLASSES[name] and type(idx) == "table" then
		local keys = {}
		for k, v in pairs(idx) do if type(v) == "function" then keys[#keys + 1] = k end end
		for _, k in ipairs(keys) do idx[k] = wrapped(idx[k], name .. "." .. k) end
	end
end
for k, v in pairs(UIManager) do
	if type(v) == "function" and k ~= "getUI" then UIManager[k] = wrapped(v, "UIManager." .. k) end
end
-- the global functions too (the engine's and the shipped Lua's: one answer per name is enough to see which the update reads)
for name, fn in pairs(_G) do
	if type(fn) == "function" and name ~= "print" and name ~= "pcall" and name ~= "xpcall" and name ~= "error" and name ~= "assert" and name ~= "ipairs" and name ~= "pairs" and name ~= "next"
		and name ~= "tostring" and name ~= "tonumber" and name ~= "type" and name ~= "select" and name ~= "rawget" and name ~= "rawset" and name ~= "setmetatable" and name ~= "getmetatable"
		and name ~= "unpack" and name ~= "loadstring" and name ~= "require" and name ~= "coroutine" and not string.find(name, "^Pzr") then
		_G[name] = wrapped(fn, "G:" .. name)
	end
end
local update = ISHotbar.update
ISHotbar.update = function(self, ...)
	ON = true
	local r = update(self, ...)
	ON = false
	return r
end
-- the hotbar object's own copy of the function, when the class function was copied into it
local ui = UIManager.getUI()
for i = 0, ui:size() - 1 do
	local t = ui:get(i):getTable()
	if t and t.Type == "ISHotbar" then rawset(t, "update", ISHotbar.update) end
end
local function collect(tag)
	LOG, SEEN = {}, {}
	P.wait(5)
	P.emit("hotbar_calls", { tag = tag, rows = LOG })
end
P.wait(30)
collect("before_escape")
P.key("Escape")
P.wait(30)
collect("with_escape_menu")
P.key("Escape")
P.wait(30)
P.emit("end", {})
