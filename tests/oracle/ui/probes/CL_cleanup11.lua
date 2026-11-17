-- context: world
-- Cleanup measurements, part 11 (2026-11-15): how often the `update` of the root elements runs in 30 frames in three states: the normal start, with the hotbar hidden by its own
-- `setVisible(false)`, and with the Escape menu open. Rows `updates`: counts by root type.
local counts = {}
local TYPES = { "ISHotbar", "ISInventoryPage", "ISCharacterInfoWindow", "ISEquippedItem", "ISButtonPrompt", "WaterMarkUI", "MainScreen" }
local ui = UIManager.getUI()
local function wrapRoots()
	for i = 0, ui:size() - 1 do
		local t = ui:get(i):getTable()
		if t and t.Type then
			for _, name in ipairs(TYPES) do
				if t.Type == name and not rawget(t, "pzr_wrapped") then
					local original = t.update
					rawset(t, "pzr_wrapped", true)
					rawset(t, "update", function(self, ...)
						counts[name] = (counts[name] or 0) + 1
						if original then return original(self, ...) end
					end)
				end
			end
		end
	end
end
local function window(tag)
	counts = {}
	P.wait(30)
	local copy = {}
	for k, v in pairs(counts) do copy[k] = v end
	P.emit("updates", { tag = tag, counts = copy })
end
P.wait(30)
wrapRoots()
window("normal")
local hotbar
for i = 0, ui:size() - 1 do
	local t = ui:get(i):getTable()
	if t and t.Type == "ISHotbar" then hotbar = ui:get(i) end
end
hotbar:setVisible(false)
window("hotbar_hidden_by_itself")
hotbar:setVisible(true)
P.wait(5)
P.key("Escape")
P.wait(10)
wrapRoots()
window("escape_menu_open")
P.key("Escape")
P.wait(20)
window("after_close")
P.emit("end", {})
