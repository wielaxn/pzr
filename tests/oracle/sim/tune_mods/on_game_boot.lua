-- Tuning mod (spec/sim/tunable-constants.md): inside a game boot event handler, the last event before the engine's copy of the table (if any).
-- It doubles every number in the global table ZomboidGlobals of the shipped media/lua/shared/defines.lua.
Events.OnGameBoot.Add(function()
local factor = 2
for key, value in pairs(ZomboidGlobals) do
    if type(value) == "number" then ZomboidGlobals[key] = value * factor end
end
PZR_TUNE_APPLIED = (PZR_TUNE_APPLIED or 0) + 1
end)
