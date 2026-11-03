-- load-order marker: records which shipped globals already exist when this file runs.
PzrOrderSeen = PzrOrderSeen or {}
PzrOrderSeen["V"] = "luautils=" .. type(luautils) .. ",ISFluidUtil=" .. type(ISFluidUtil) .. ",SFarmingSystem=" .. type(SFarmingSystem)
