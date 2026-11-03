-- Experiment E23 probe (explore scenario): every zone of the meta grid's zone list (name, type, bounds, geometry
-- kind, point count), and the zones found at a few squares. Our own code.
local emit = ...
local function js(s) return PzrItemsDump.jsonString(tostring(s)) end
local mg = getWorld():getMetaGrid()
local zones = mg:getZones()
emit('{"kind":"zmeta","zones":' .. zones:size() .. "}")
for i = 0, zones:size() - 1 do
    local z = zones:get(i)
    local kind = z:isPolygon() and "polygon" or (z:isPolyline() and "polyline" or (z:isRectangle() and "rect" or "other"))
    local pts = 0
    if not z:isRectangle() then
        local ok, t = pcall(function() return z:getPointsToLua() end)
        if ok and t and type(t) ~= "table" then
            local okSize, n = pcall(function() return t:size() end)
            if okSize then pts = n end
        end
    end
    emit('{"kind":"zone","i":' .. i .. ',"name":' .. js(z:getName()) .. ',"type":' .. js(z:getType())
        .. ',"x":' .. z:getX() .. ',"y":' .. z:getY() .. ',"z":' .. z:getZ() .. ',"w":' .. z:getWidth()
        .. ',"h":' .. z:getHeight() .. ',"geom":"' .. kind .. '","points":' .. pts .. "}")
end
for _, p in ipairs({ { 12120, 1250, 0 }, { 10600, 9400, 0 }, { 11000, 9700, 0 }, { 8000, 11500, 0 } }) do
    local list = getZones(p[1], p[2], p[3])
    local parts = {}
    if list then for j = 0, list:size() - 1 do parts[#parts + 1] = js(list:get(j):getType() .. ":" .. list:get(j):getName()) end end
    local vz = getVehicleZoneAt(p[1], p[2], p[3])
    emit('{"kind":"zat","x":' .. p[1] .. ',"y":' .. p[2] .. ',"zones":[' .. table.concat(parts, ",") .. '],"vehicle":'
        .. (vz and js(vz:getName() .. "/" .. vz:getType()) or "null") .. "}")
end
