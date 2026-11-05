-- Prints the erosion clock a freshly started world reports, after one timer call (ten game minutes) and after 288 calls (two game
-- days) (spec writer, erosion data spec). One line: {"etick":N,"after1":N,"after288":N}.
local emit = ...
local main = getErosion()
local e0 = main:getEtick()
main:mainTimer()
local e1 = main:getEtick()
for _ = 2, 288 do main:mainTimer() end
emit('{"etick":' .. e0 .. ',"after1":' .. e1 .. ',"after288":' .. main:getEtick() .. '}')
