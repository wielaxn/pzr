-- context: world
-- Cleanup measurements, part 4 (2026-11-15): the character window shown at the start of a game, element by element (type, place, size), and the widths of the texts it
-- holds in the fonts it uses; the stock's window is 363 wide, ours 388 (the list of CL_cleanup.lua). Rows `window_tree`, `text_widths`.
local function strip(v) return (string.gsub(tostring(v), "@%x+", "")) end
local ui = UIManager.getUI()
local window
for i = 0, ui:size() - 1 do
	local e = ui:get(i)
	local t = e:getTable()
	if t and t.Type == "ISCharacterInfoWindow" then window = t end
end
local rows = {}
local function walk(t, depth)
	if depth > 5 then return end
	local e = t.javaObject
	rows[#rows + 1] = string.rep("  ", depth) .. tostring(t.Type) .. " " .. e:getX() .. "," .. e:getY() .. "," .. e:getWidth() .. "," .. e:getHeight() .. " vis=" .. tostring(e:isVisible())
	for _, ct in pairs(t.children or {}) do
		if type(ct) == "table" and ct.javaObject then walk(ct, depth + 1) end
	end
end
if window then walk(window, 0) end
P.emit("window_tree", { rows = rows })

local STRINGS = { "Info", "Skills", "Health", "Protection", "Temperature", "Corine Whaley", "Custom Occupation", "Discovered Recipes and Media", "Zombies Killed", "Weight",
	"Longer Braids", "Change", "Inventory", "Ground", "Apple" }
local FONTS = { "Small", "Medium", "Large", "NewSmall", "NewMedium", "NewLarge", "Code" }
local widths = {}
local tm = getTextManager()
for _, font in ipairs(FONTS) do
	local f = UIFont[font]
	if f then
		for _, text in ipairs(STRINGS) do
			widths[#widths + 1] = font .. "|" .. text .. "|" .. tostring(tm:MeasureStringX(f, text))
		end
		widths[#widths + 1] = font .. "|height|" .. tostring(tm:getFontHeight(f))
	end
end
P.emit("text_widths", { rows = widths })
P.emit("end", {})
