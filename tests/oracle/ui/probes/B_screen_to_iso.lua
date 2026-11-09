-- context: world
-- screenToIsoX/Y: linearity, offsets, floor term, zoom truncation. Spec: scaling S16.
local function f(x, y, z) return screenToIsoX(0, x, y, z), screenToIsoY(0, x, y, z) end
local pts = {{0, 0, 0}, {128, 0, 0}, {0, 64, 0}, {128, 64, 0}, {640, 360, 0}, {640.9, 360.9, 0}, {641, 361, 0}, {1000, 200, 0}, {640, 360, 1}, {640, 360, 2}, {-5.5, -5.5, 0}}
for i, p in ipairs(pts) do
	local X, Y = f(p[1], p[2], p[3])
	P.emit("iso", {i = i, x = p[1], y = p[2], z = p[3], X = X, Y = Y})
end
-- fit offsets: X = (sx + offX + 2 (sy + offY)) / 128 + 3 z ; Y = -(sx + offX - 2 (sy + offY)) / 128 + 3 z with sx, sy cut and multiplied by zoom
local X0, Y0 = f(0, 0, 0)
local X1, Y1 = f(128, 0, 0)
local X2, Y2 = f(0, 64, 0)
P.emit("steps", {dX_per_128x = X1 - X0, dY_per_128x = Y1 - Y0, dX_per_64y = X2 - X0, dY_per_64y = Y2 - Y0, zoom = getCore():getZoom(0), left = getPlayerScreenLeft(0), top = getPlayerScreenTop(0)})
