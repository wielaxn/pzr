-- Shared helpers of the motion scenario scripts (loaded by each script with Pz.lib()).
-- A "line" is a straight run of free squares found on the stock map near the solo spawn (see tests/oracle/motion/README in the spec).
local M = {}

-- the middle of an open grass field north of the town: eight arms of 18 free squares (free and with no blocked edge) run from it
M.CENTRE = { x = 10628.5, y = 9278.5 }

-- world lines (x, y of the first square; step per square), measured free of objects and blocking edges
M.EAST = { x = 10856.5, y = 10050.5, dx = 1, dy = 0, len = 88 }
M.SOUTH = { x = 10856.5, y = 9984.5, dx = 0, dy = 1, len = 88 }
M.SE = { x = 10920.5, y = 9984.5, dx = 1, dy = 1, len = 39 }

-- no population: multipliers 0 (no zombie is made on a chunk load), every zombie of the world removed
function M.quiet(noclip)
    Pz.keepClear = true
    Pz.call(Pz.player(), "setNoClip", noclip and true or false)
    local inv = Pz.player():getInventory()
    if inv:getCapacityWeight() > 5 then Pz.call(inv, "RemoveAll", "Base.Axe") end
    Pz.log({ ev = "quiet_weight", carried = inv:getCapacityWeight() })
    Pz.set("ZombieConfig.PopulationMultiplier", 0)
    Pz.set("ZombieConfig.PopulationStartMultiplier", 0)
    Pz.set("ZombieConfig.PopulationPeakMultiplier", 0)
    getWorld():ForceKillAllZombies()
    Pz.clearZombies()
end

function M.hold(keys, down)
	for _, k in ipairs(keys) do Pz.key(k, down) end
end

function M.release(keys)
	for i = #keys, 1, -1 do Pz.key(keys[i], false) end
end

function M.dist(p, x0, y0) return math.sqrt((p:getX() - x0) ^ 2 + (p:getY() - y0) ^ 2) end

-- stand on the start of a line, wait for the world and the animation to settle
function M.place(line, from_end)
	local x, y = line.x, line.y
	if from_end then x, y = x + line.dx * line.len, y + line.dy * line.len end
	Pz.tpHold(x, y, 0, 60)
	Pz.wait(90)
	return x, y
end

-- hold the keys and walk until `tiles` have been covered or `cap` updates passed; records every update under `tag`
function M.run(tag, keys, tiles, cap, x0, y0)
	local p = Pz.player()
	Pz.rec(tag)
	Pz.wait(30)
	local n0 = Pz.n()
	Pz.log({ ev = "press", tag = tag, keys = keys })
	M.hold(keys, true)
	while M.dist(p, x0, y0) < tiles and Pz.n() - n0 < cap and not p:isDead() do Pz.wait(1) end
	Pz.log({ ev = "release", tag = tag })
	M.release(keys)
	Pz.wait(60)
	Pz.rec(nil)
end

-- true while the player is neither dead nor lying on the ground (a downed player takes no movement keys and zombies stop chasing it: every later reading is void)
function M.upright()
    local p = Pz.player()
    if Pz.call(p, "isDead") then return false end
    local st = Pz.call(p, "getCurrentStateName")
    return st ~= "PlayerOnGroundState" and st ~= "PlayerFallDownState"
end

-- walk back and forth along the east-west arm of the field for `seconds` (legs of `leg` updates), holding the gait keys
function M.shuttle(gaitKeys, seconds, leg)
    leg = leg or 240
    local n0 = Pz.n()
    local function keys(dir) local k = {} for _, x in ipairs(gaitKeys) do k[#k + 1] = x end for _, x in ipairs(dir) do k[#k + 1] = x end return k end
    while Pz.n() - n0 < seconds * 60 do
        local a = keys({ "s", "d" })
        M.hold(a, true)
        Pz.wait(leg)
        M.release(a)
        local b = keys({ "w", "a" })
        M.hold(b, true)
        Pz.wait(leg)
        M.release(b)
    end
end

-- one event with the weather and light that bear on sight
function M.climateNote(tag)
    local cm = getClimateManager()
    Pz.log({ ev = "climate", tag = tag, rain = Pz.call(cm, "getRainIntensity"), fog = Pz.call(cm, "getFogIntensity"), night = Pz.call(cm, "getNightStrength"),
        light = Pz.call(cm, "getDayLightStrength"), hour = getGameTime():getTimeOfDay() })
end

-- one zombie made at (x, y) facing the point (fx, fy); returns it (or nil)
function M.zombie(x, y, fx, fy, crawler)
    local z = Pz.addZombie(x, y, 0, "Generic01", crawler)
    if not z then return nil end
    local dx, dy = fx - x, fy - y
    local len = math.sqrt(dx * dx + dy * dy)
    Pz.call(z, "setForwardDirection", Vector2.new(dx / len, dy / len))
    return z
end

function M.removeZombie(z)
    Pz.call(z, "removeFromWorld")
    Pz.call(z, "removeFromSquare")
end

-- put the clock at hour h and keep it there (one thread; call again to change the hour)
local heldHour = nil
function M.holdHour(h)
    local first = heldHour == nil
    heldHour = h
    if not first then return end
    Pz.spawn(function()
        while true do
            getGameTime():setTimeOfDay(heldHour)
            Pz.wait(1)
        end
    end)
end

return M
