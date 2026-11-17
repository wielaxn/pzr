-- context: menu
-- GameTime:daysInMonth(year, month): the month's index base and the leap year. Rows: sb_days.
local gt = GameTime.getInstance()
local out = {}
for _, y in ipairs({ 1993, 1996 }) do
	for m = -1, 12 do
		local ok, v = pcall(function() return gt:daysInMonth(y, m) end)
		out[#out + 1] = y .. "/" .. m .. "=" .. tostring(ok and v or "err")
	end
end
P.emit("sb_days", { r = table.concat(out, " ") })
P.done()
