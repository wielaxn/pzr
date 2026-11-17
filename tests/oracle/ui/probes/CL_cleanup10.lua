-- context: world
-- Cleanup measurements, part 10 (2026-11-15): the ordered calls the Escape menu's toggle makes on the interface list, with their answers: `toString`, `isVisible` and
-- `setVisible` of the elements, the manager's list calls and the list's `size`, `get`, `add`, `remove`, `contains` (the printed texts of elements are numbered in order
-- of first sight, S1, S2, ...). Rows `ordered`: the log of the first press and of the second press. Follows CL_cleanup8.lua.
local function strip(v) return (string.gsub(tostring(v), "@%x+", "")) end
local names, count = {}, 0
local function id(text)
	if not names[text] then count = count + 1 names[text] = "S" .. count end
	return names[text]
end
local function show(v)
	local t = type(v)
	if t == "string" then if string.find(v, "@") then return id(v) end return v end
	if t == "number" or t == "boolean" or t == "nil" then return tostring(v) end
	if t == "table" then return "table:" .. tostring(v.Type) end
	return strip(v)
end
local ON, LOG = false, {}
local SKIPTYPES = { ISButton = true, ISUISprite = true, ISLabel = true, ISPanel = true, ISScrollingListBox = true, ISInventoryPane = true, ISTabPanel = true }
local function wrapped(orig, label, wantAnswer)
	return function(...)
		local a, b = orig(...)
		if ON and #LOG < 500 then
			local self = (select(1, ...))
			local kind = ""
			if type(self) == "userdata" and string.find(label, "^UIElement") then
				local ok, t = pcall(function() return self:getTable() end)
				kind = (ok and t and tostring(t.Type)) or ""
			end
			if not SKIPTYPES[kind] then
				local args = {}
				for i = 2, select("#", ...) do args[#args + 1] = show((select(i, ...))) end
				LOG[#LOG + 1] = label .. "[" .. kind .. "](" .. table.concat(args, ",") .. ")" .. (wantAnswer and (" -> " .. show(a)) or "")
			end
		end
		return a, b
	end
end
local WANT = {
	UIElement = { toString = true, isVisible = true, setVisible = true, isReallyVisible = true },
	ArrayList = { size = true, get = true, add = true, remove = true, contains = true, indexOf = true },
}
for cls, mt in pairs(__classmetatables) do
	local name = (string.gsub(string.gsub(tostring(cls), "^class ", ""), "^.*%.", ""))
	local idx = rawget(mt, "__index")
	if WANT[name] and type(idx) == "table" then
		for k, _ in pairs(WANT[name]) do
			if type(idx[k]) == "function" then idx[k] = wrapped(idx[k], name .. "." .. k, k ~= "setVisible") end
		end
	end
end
for _, k in ipairs({ "getUI", "AddUI", "RemoveElement", "setVisibleAllUI", "isVisibleAllUI" }) do
	if type(UIManager[k]) == "function" then UIManager[k] = wrapped(UIManager[k], "UIManager." .. k, true) end
end
local function press(tag)
	LOG = {}
	ON = true
	P.key("Escape")
	P.wait(6)
	ON = false
	P.emit("ordered", { tag = tag, total = #LOG, rows = LOG })
	P.wait(30)
end
P.wait(30)
press("first")
press("second")
P.emit("end", {})
