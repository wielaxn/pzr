-- W3s: the snow squares of the ground in the stock client's own solo world: the winter ground is forced and the snow target set (0 to 100); after the picture has had time to
-- build, the game's own answer `getCell():gridSquareIsSnow(x, y, 0)` is read for a box of squares round the player (a 41 by 41 box), one row per target.
--   python3 tools/oracle/resource_guard.py run --role motion -- python3 tools/oracle/client_motion.py --accept-tos --label w3s --script tests/oracle/weather/w3s_snow_solo.lua --seconds 900
local OPEN = { x = 10628.5, y = 9278.5 }          -- the open field north of town
local function num(f) local ok, v = pcall(f) if ok then return v end return nil end
Pz.log({ ev = "start" })
Pz.time(12)
Pz.tpHold(OPEN.x, OPEN.y, 0, 60)
Pz.wait(300)
local cell = getCell()
local px, py = math.floor(OPEN.x), math.floor(OPEN.y)
local function hold(target, frames)
  for i = 1, frames do
    pcall(function() getCore():setForceSnow(true) end)
    pcall(function() cell:setSnowTarget(target) end)
    Pz.wait(1)
  end
end
for _, target in ipairs({ 100, 70, 50, 30, 15, 0, 85 }) do
  hold(target, 240)
  local rows, n = {}, 0
  for dy = -20, 20 do
    local line = {}
    for dx = -20, 20 do
      local ok, v = pcall(function() return cell:gridSquareIsSnow(px + dx, py + dy, 0) end)
      local c = (ok and v) and "1" or "0"
      if c == "1" then n = n + 1 end
      line[#line + 1] = c
    end
    rows[#rows + 1] = table.concat(line)
  end
  Pz.log({ ev = "snow", target = target, readback = num(function() return cell:getSnowTarget() end), force = num(function() return getCore():isForceSnow() and 1 or 0 end), x0 = px - 20, y0 = py - 20, count = n, rows = rows,
    season = num(function() return getClimateManager():getSeasonId() end) })
end
getCore():setForceSnow(false)
Pz.log({ ev = "done" })
Pz.done()
