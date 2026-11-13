-- Drawn-picture check of the face probe (the cone audit of 2026-11-11, step 3): the stock frame at chosen updates of a turn, the world paused.
-- Per chosen update three pictures of the same paused frame: lit (normal), flat (lighting off, vision polygon on) and flat without the vision polygon;
-- the ratio of the last two is the polygon's shadow, whose edge is the cone as drawn (tests/oracle/motion/cone_face_picture.py). Each moment also logs a
-- "pic" event (the player's exact place, look vector, aim vector, body angle, the can-see and could-see flags, the camera and the screen places of the
-- player and the points one square away along x and y) and the java agent of .local/oracle-hooks (bonedump2.jar, started together with bonetrace.jar) writes the bones.
-- Needs the client started with -debug (the debug options) and 1280x720. Input goes through the runner without waiting (the script's own request numbers).
-- Cases: aim180 (aim input held, the pointer swung from east to west), walk90 (keys east to south), run180 (shift, east to west).
local M = Pz.lib("lib.lua")
M.quiet(true)
local p = Pz.player()
local C = M.CENTRE
local HALF = 9
local reqSeq = 0
local function fire(action, value)
    reqSeq = reqSeq + 1
    local w = getFileWriter("pzr_motion_keys.txt", true, true)
    if w then w:write(reqSeq .. "|" .. action .. "|" .. value .. "\n") w:close() end
end

local function readAck()
    local r = getFileReader("pzr_motion_keys_ack.txt", false)
    if not r then return 0 end
    local line = r:readLine()
    r:close()
    return tonumber(line) or 0
end

local function setSpeed(n) pcall(function() UIManager.getSpeedControls():SetCurrentGameSpeed(n) end) end
local function option(name, value) pcall(function() getDebugOptions():setBoolean(name, value) end) end

-- the three pictures of one paused moment, taken one after the other from OnTickEvenPaused
local PHASES = {
    { suffix = "lit", lighting = true, polygon = true },
    { suffix = "flat", lighting = false, polygon = true },
    { suffix = "flatnp", lighting = false, polygon = false },
}
local shotWait, shotName, phase = nil, nil, 0
local function askShot(name)
    fire("shot", name)
    shotWait = reqSeq
end
local function setPhase(i)
    local ph = PHASES[i]
    option("FBORenderChunk.NoLighting", not ph.lighting)
    option("FBORenderChunk.RenderVisionPolygon", ph.polygon)
    askShot(shotName .. "_" .. ph.suffix)
end
Events.OnTickEvenPaused.Add(function()
    if not shotWait or readAck() < shotWait then return end
    phase = phase + 1
    if phase <= #PHASES then
        setPhase(phase)
    else
        option("FBORenderChunk.NoLighting", false)
        option("FBORenderChunk.RenderVisionPolygon", true)
        shotWait = nil
        setSpeed(1)
    end
end)

local function hideUi()
    local ok, ui = pcall(UIManager.getUI)
    if ok and ui then
        for i = 0, ui:size() - 1 do pcall(function() ui:get(i):setVisible(false) end) end
    end
    pcall(function() UIManager.setVisibleAllUI(false) end)
    pcall(function() p:setShowTag(false) p:setShowAdminTag(false) end)
end

local lookV, aimV = Vector2.new(), Vector2.new()
local function picEvent(name, tag)
    local c = getCell()
    local px, py = p:getX(), p:getY()
    local bx, by = math.floor(px), math.floor(py)
    local see, could = {}, {}
    for dy = -HALF, HALF do
        for dx = -HALF, HALF do
            local sq = c:getGridSquare(bx + dx, by + dy, 0)
            if sq then
                see[#see + 1] = sq:isCanSee(0) and "1" or "0"
                could[#could + 1] = sq:isCouldSee(0) and "1" or "0"
            else
                see[#see + 1] = "x"
                could[#could + 1] = "x"
            end
        end
    end
    local e = { ev = "pic", name = name, tag = tag, x = px, y = py, bx = bx, by = by, see = table.concat(see), could = table.concat(could),
        zoom = getCore():getZoom(0), camx = getCameraOffX(), camy = getCameraOffY(), z = p:getZ() }
    local look = Pz.call(p, "getLookVector", lookV)
    if look then e.lx, e.ly = look:getX(), look:getY() end
    local aim = Pz.call(p, "getAimVector", aimV)
    if aim then e.ax, e.ay = aim:getX(), aim:getY() end
    e.sx0 = IsoUtils.XToScreen(px, py, 0, 0)
    e.sy0 = IsoUtils.YToScreen(px, py, 0, 0)
    e.sxx = IsoUtils.XToScreen(px + 1, py, 0, 0)
    e.syx = IsoUtils.YToScreen(px + 1, py, 0, 0)
    e.sxy = IsoUtils.XToScreen(px, py + 1, 0, 0)
    e.syy = IsoUtils.YToScreen(px, py + 1, 0, 0)
    Pz.log(e)
end

local function takeShots(name, tag)
    picEvent(name, tag)
    shotName, phase = name, 1
    setPhase(1)
    setSpeed(0)
    while shotWait do coroutine.yield() end
end

hideUi()
pcall(function() getCore():setShowYourUsername(false) end)
Pz.call(getCore(), "setOptionPanCameraWhileAiming", false)
M.holdHour(12)
Pz.tpHold(C.x, C.y, 0, 60)
Pz.wait(600)

local prevLook, t0 = nil, nil
local lookTmp = Vector2.new()
local function lookAngle()
    local v = Pz.call(p, "getLookVector", lookTmp)
    if not v then return nil end
    return math.deg(math.atan2(v:getY(), v:getX()))
end

-- run a case: `start` presses what begins the turn; shots are taken `ks` updates after the look vector first moves
local function wrapDeg(a) return (a + 180) % 360 - 180 end
local function runCase(tag, setup, start, finish, ks)
    Pz.tpHold(C.x, C.y, 0, 45)
    Pz.wait(60)
    Pz.rec(tag)
    setup()
    Pz.log({ ev = "case_begin", tag = tag })
    local base = lookAngle()
    start()
    Pz.log({ ev = "case_start", tag = tag })
    local n0, t = Pz.n(), nil
    local want = {}
    for _, k in ipairs(ks) do want[k] = true end
    local last = ks[#ks]
    while true do
        Pz.wait(1)
        local a = lookAngle()
        if a and base and not t and math.abs(wrapDeg(a - base)) > 0.5 then t = Pz.n() Pz.log({ ev = "look_moves", tag = tag }) end
        if t then
            local k = Pz.n() - t
            if want[k] then takeShots(tag .. "_" .. k, tag) end
            if k > last then break end
        elseif Pz.n() - n0 > 400 then Pz.log({ ev = "no_turn", tag = tag }) break end
    end
    finish()
    Pz.log({ ev = "end", tag = tag })
    Pz.wait(60)
    Pz.rec(nil)
end

local MOUSE = { E = "935,508", W = "345,212" }
-- the pointer places of cone.lua (330 pixels from the screen's middle); the player stands at the middle of the screen
runCase("aim180",
    function() fire("move", MOUSE.E) Pz.wait(10) fire("mousedown", "3") Pz.wait(120) end,
    function() fire("move", MOUSE.W) end,
    function() fire("mouseup", "3") end,
    { 5, 10, 16, 24, 34, 50 })

runCase("walk90",
    function() fire("down", "s") fire("down", "d") Pz.wait(90) end,
    function() fire("up", "d") fire("down", "a") end,
    function() fire("up", "s") fire("up", "a") end,
    { 4, 8, 14, 22 })

runCase("run180",
    function() fire("down", "shift") fire("down", "s") fire("down", "d") Pz.wait(90) end,
    function() fire("up", "s") fire("up", "d") fire("down", "w") fire("down", "a") end,
    function() fire("up", "w") fire("up", "a") fire("up", "shift") end,
    { 6, 12, 20, 32 })

if not Pz.suite then Pz.done() end
