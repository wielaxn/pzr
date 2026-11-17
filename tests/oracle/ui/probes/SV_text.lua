-- context: menu
-- The texts the load check of the main menu builds, in the stock client: getTextOrNull and getText of the game-mode keys. Rows: sv_text.
local function S(v) if v == nil then return "nil" end return tostring(v) end
P.wait(60)
local rows = {}
for _, key in ipairs({ "IGUI_Gametime_Apocalypse", "IGUI_Gametime_Sandbox", "IGUI_Gametime_GameMode", "UI_mainscreen_SavefileName", "UI_worldscreen_SavefileVersion", "IGUI_Gametime_Nope" }) do
	rows[#rows + 1] = key .. " getTextOrNull=" .. S(getTextOrNull(key)) .. " getText=" .. S(getText(key)) .. " getText1=" .. S(getText(key, "ARG"))
end
rows[#rows + 1] = "world=" .. S(getText("UI_worldscreen_SavefileVersion", 251, 251))
P.emit("sv_text", { r = table.concat(rows, " ;; ") })
P.done()
