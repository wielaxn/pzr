-- The season object given day number 0 of every month, and the last day of the previous month, for a few years (spec writer, erosion
-- data spec: the game passes the player's day of month minus one). One line per case: [year, month0, day, season, season day, season days].
local emit = ...
local clone = getErosion():getSeasons():clone()
local MONTH_DAYS = { 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31 }
for _, year in ipairs({ 1993, 1996, 2001 }) do
    for m = 0, 11 do
        local prevM = (m + 11) % 12
        local prevY = (m == 0) and (year - 1) or year
        local pd = MONTH_DAYS[prevM + 1]
        if prevM == 1 and (prevY % 4 == 0 and (prevY % 100 ~= 0 or prevY % 400 == 0)) then pd = 29 end
        clone:setDay(0, m, year)
        local a = { clone:getSeason(), clone:getSeasonDay(), clone:getSeasonDays() }
        clone:setDay(pd, prevM, prevY)
        local b = { clone:getSeason(), clone:getSeasonDay(), clone:getSeasonDays() }
        clone:setDay(1, m, year)
        local c = { clone:getSeason(), clone:getSeasonDay(), clone:getSeasonDays() }
        emit(string.format("[%d,%d,[%s],[%s],[%s]]", year, m, table.concat(a, ","), table.concat(b, ","), table.concat(c, ",")))
    end
end
