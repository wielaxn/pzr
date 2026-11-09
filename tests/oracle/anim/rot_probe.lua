-- Experiment: the zombie rot stage drawn by the game for the current world age (spec/render/models-materials.md MM2).
-- Run with a sandbox TimeSinceApo value (tools/oracle/run.py --scenario explore --probe-lua ... --sandbox TimeSinceApo=N): prints the world age in days and the stage counts of 1000 draws.
local emit = ...
local ok, age = pcall(function() return getWorld():getWorldAgeDays() end)
emit("worldAgeDays " .. tostring(ok and age or ("ERR " .. tostring(age))))
local z
local okz, err = pcall(function() z = IsoZombie.new(getCell()) end)
emit("zombie " .. tostring(okz) .. " " .. tostring(err))
if z then
    local hv = z:getHumanVisual()
    local counts = { 0, 0, 0 }
    for i = 1, 1000 do
        local okp, st = pcall(function() return hv:pickRandomZombieRotStage() end)
        if okp and st and counts[st] then counts[st] = counts[st] + 1 end
    end
    emit(string.format("stages 1=%d 2=%d 3=%d", counts[1], counts[2], counts[3]))
end
