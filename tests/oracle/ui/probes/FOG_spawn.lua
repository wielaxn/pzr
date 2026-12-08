-- context: menu
-- Where the next new character spawns (task FOG-SHADOW-LOOK, harness author, 2026-11-21): the world's own spawn setters (public Lua API), set at the main menu before the solo world starts, to the
-- kitchen of our window scene (10714,9988). The creation screens' NEXT press may set them again; the world script reads the player's start place back. Rows `spawn`.
local TARGET_X, TARGET_Y = 10714, 9988
local CELL = 300
local world = getWorld()
local cx, cy = math.floor(TARGET_X / CELL), math.floor(TARGET_Y / CELL)
local ok = pcall(function()
	world:setLuaSpawnCellX(cx)
	world:setLuaSpawnCellY(cy)
	world:setLuaPosX(TARGET_X - cx * CELL)
	world:setLuaPosY(TARGET_Y - cy * CELL)
	world:setLuaPosZ(0)
end)
P.emit("spawn", { ok = tostring(ok), cell = cx .. "," .. cy, pos = (TARGET_X - cx * CELL) .. "," .. (TARGET_Y - cy * CELL) })
