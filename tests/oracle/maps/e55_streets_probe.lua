-- Experiment E55 probe (explore scenario): the Nav zones the server holds inside the E55 test area (x 1000 to 1300,
-- y 7100 to 7400), in list order. Our own code.
local emit = ...
local zones = getWorld():getMetaGrid():getZones()
for i = 0, zones:size() - 1 do
    local z = zones:get(i)
    if z:getType() == "Nav" and z:getX() >= 1000 and z:getX() < 1300 and z:getY() >= 7100 and z:getY() < 7400 then
        emit(string.format("%s|%d|%d|%d|%d", z:getName(), z:getX(), z:getY(), z:getWidth(), z:getHeight()))
    end
end
