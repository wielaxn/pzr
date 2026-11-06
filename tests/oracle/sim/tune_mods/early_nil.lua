-- Tuning mod (spec/sim/tunable-constants.md): top level of a server file; removes one key (HungerIncrease) from ZomboidGlobals and doubles the rest.
ZomboidGlobals.HungerIncrease = nil
for key, value in pairs(ZomboidGlobals) do
    if type(value) == "number" then ZomboidGlobals[key] = value * 2 end
end
