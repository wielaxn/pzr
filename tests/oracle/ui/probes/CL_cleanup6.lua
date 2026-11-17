-- context: world
-- Cleanup measurements, part 6 (2026-11-15): the interface after Escape is pressed once, twice, three times, ten times in a row (one frame apart and twenty frames
-- apart), and mixed with other keys. Rows `escape`: the visible interface elements by type after each case, and the Lua errors the case raised.
local function visible()
	local ui, rows = UIManager.getUI(), {}
	for i = 0, ui:size() - 1 do
		local e = ui:get(i)
		local t = e:getTable()
		if e:isVisible() then rows[#rows + 1] = tostring(t and t.Type) .. " " .. e:getX() .. "," .. e:getY() .. "," .. e:getWidth() .. "," .. e:getHeight() end
	end
	return rows
end
local function case(tag, keys, gap)
	for _, key in ipairs(keys) do
		P.key(key)
		P.wait(gap)
	end
	P.wait(40)
	local rows = visible()
	P.emit("escape", { tag = tag, count = #rows, rows = rows })
end
P.wait(30)
case("start", {}, 1)
case("one", { "Escape" }, 1)
case("two", { "Escape" }, 1)
case("three", { "Escape" }, 1)
case("five_fast", { "Escape", "Escape", "Escape", "Escape", "Escape" }, 1)
case("twenty_fast", { "Escape", "Escape", "Escape", "Escape", "Escape", "Escape", "Escape", "Escape", "Escape", "Escape", "Escape", "Escape", "Escape", "Escape", "Escape", "Escape", "Escape", "Escape", "Escape", "Escape" }, 1)
case("mixed", { "Escape", "Tab", "Escape", "space", "Escape", "enter", "Escape" }, 2)
case("mixed_again", { "Escape", "Tab", "Escape", "space", "Escape", "enter", "Escape" }, 2)
P.emit("end", {})
