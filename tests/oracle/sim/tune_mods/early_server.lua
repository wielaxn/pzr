-- Tuning mod (spec/sim/tunable-constants.md): top level of a server file, loaded with the server Lua folder, before the game boot event.
-- It doubles every number in the global table ZomboidGlobals of the shipped media/lua/shared/defines.lua.
local factor = 2
for key, value in pairs(ZomboidGlobals) do
    if type(value) == "number" then ZomboidGlobals[key] = value * factor end
end
PZR_TUNE_APPLIED = (PZR_TUNE_APPLIED or 0) + 1
