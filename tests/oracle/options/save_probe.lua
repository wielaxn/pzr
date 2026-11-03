-- Write the world to disk (the save folder gets its sandbox file) and report what the options are at that point.
local emit = ...
local so = getSandboxOptions()
emit("before\tZombies=" .. so:getOptionByName("Zombies"):getValueAsString() .. "\tFoodLootNew=" .. so:getOptionByName("FoodLootNew"):getValueAsString())
save(false)
emit("done")
