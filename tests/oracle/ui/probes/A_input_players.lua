-- context: menu
-- Rule I31: per-player screen rectangles from the Lua-visible functions (menu: one local player).
local rows = {}
for i = 0, 3 do
	rows[#rows + 1] = i .. ":" .. getPlayerScreenLeft(i) .. "," .. getPlayerScreenTop(i) .. "," .. getPlayerScreenWidth(i) .. "," .. getPlayerScreenHeight(i)
end
P.emit("player_rects", { rows = rows, screenW = getCore():getScreenWidth(), screenH = getCore():getScreenHeight(), activePlayers = getNumActivePlayers() })
