-- lt6: control for the food age of a fill: an apple made by script (instanceItem) at world age 10 days, before and after it is put in a container, and after setAutoAge. Our own harness code.
local function rd(f) local ok, v = pcall(f); if ok then return v end return "ERR:" .. tostring(v) end
local wa0 = gt:getWorldAgeHours()
setWorldAge(240)
local sq = freeSquare(true)
local c = ItemContainer.new("counter", sq, nil); c:setSourceGrid(sq); c:setCapacity(50)
local it = instanceItem("Base.Apple")
local rows = {}
rows[#rows + 1] = {step="made", age=rd(function() return it:getAge() end), rotten=rd(function() return it:isRotten() end)}
c:AddItem(it)
rows[#rows + 1] = {step="in_container", age=rd(function() return it:getAge() end), rotten=rd(function() return it:isRotten() end)}
rd(function() it:setAutoAge() end)
rows[#rows + 1] = {step="after_setAutoAge", age=rd(function() return it:getAge() end), rotten=rd(function() return it:isRotten() end)}
local it2 = instanceItem("Base.Apple")
rd(function() it2:setAutoAge() end)
rows[#rows + 1] = {step="made_then_setAutoAge", age=rd(function() return it2:getAge() end), rotten=rd(function() return it2:isRotten() end)}
local it3 = instanceItem("Base.Apple"); rd(function() it3:setAge(0) end)
rows[#rows + 1] = {step="setAge0", age=rd(function() return it3:getAge() end)}
ctx.emit({kind="lt6", wa=gt:getWorldAgeHours(), rows=rows})
setWorldAge(wa0)
ctx.emit({kind="lt6_done"})
