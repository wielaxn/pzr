-- context: menu
-- Rule I32: key names from the Keyboard class and the global getKeyName / getKeyCode.
local codes = { 1, 14, 15, 28, 29, 30, 42, 54, 56, 57, 59, 71, 156, 199, 200, 211, 219, 10000, 10001, 10002, 0, 255 }
local rows = {}
for _, c in ipairs(codes) do
	local raw = Keyboard.getKeyName and Keyboard.getKeyName(c) or "n/a"
	rows[#rows + 1] = c .. ":" .. tostring(raw) .. " | " .. tostring(getKeyName(c))
end
P.emit("names", rows)
P.emit("codes", { esc = getKeyCode("ESCAPE"), w = getKeyCode("W"), leftShift = getKeyCode("Left SHIFT"), rightAlt = getKeyCode("Right ALT"), unknown = getKeyCode("NoSuchKeyName"), rawIndexW = Keyboard.getKeyIndex and Keyboard.getKeyIndex("W") or -1 })
