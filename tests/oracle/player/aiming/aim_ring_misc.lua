-- Aim ring, third script: a shove with no aim input (does the marker show while the attack animation sets the aiming flag), the option's range
-- (setOptionMaxCrosshairOffset with the menu's values), and the marker in a paused world (the shot handshake of tests/oracle/player_motion/replay.lua).
-- Scenes (tag): m_shove (space held, bare hands, pointer at 900,300: the log lines say whether the flag was true), m_paused (Left Ctrl held, world paused).
local M = Pz.lib("lib.lua")
M.quiet(true)
local p = Pz.player()
local C = M.CENTRE
local core = getCore()
Pz.tpHold(C.x, C.y, 0, 45)
Pz.wait(60)
M.holdHour(12)
core:setOptionPanCameraWhileAiming(false)
pcall(function() UIManager.setVisibleAllUI(false) end)

for _, v in ipairs({ 100, 50, 20, 11, 10, 5, 0 }) do
    core:setOptionMaxCrosshairOffset(v)
    Pz.log({ ev = "clamp", set = v, read = core:getOptionMaxCrosshairOffset() })
end
core:setOptionMaxCrosshairOffset(5)

local function snap(tag)
    Pz.log({ ev = "snap", tag = tag, aiming = Pz.call(p, "isAiming"), mx = getMouseX(), my = getMouseY(), zoom = core:getZoom(0), iso = core:getIsoCursorVisibility(),
             shoving = p:getVariableBoolean("bShoveAiming"), attacking = Pz.call(p, "isAttacking"), hostile = Pz.call(p, "isPerformingHostileAnimation"),
             shoveAnim = Pz.call(p, "isPerformingShoveAnimation"), strafing = Pz.call(p, "isStrafing") })
    Pz.shot(tag)
end

Pz.mouse(900, 300) Pz.wait(20)
-- a shove: the melee key (space) with no aim input; the shot is asked for while the animation plays (the log line says if the flag was on)
Pz.spawn(function()
    for i = 1, 70 do
        Pz.log({ ev = "shove_flag", i = i, aiming = Pz.call(p, "isAiming"), shoveAnim = Pz.call(p, "isPerformingShoveAnimation") })
        Pz.wait(1)
    end
end)
Pz.key("space", true) Pz.wait(2)
snap("m_shove")
Pz.key("space", false) Pz.wait(80)

-- the paused world: replay.lua's handshake, kept to the end of the script because it moves the request numbers off the helpers'
Pz.key("ctrl", true) Pz.wait(40)
local reqSeq = 900000
local waiting = nil
local function readAck()
    local r = getFileReader("pzr_motion_keys_ack.txt", false)
    if not r then return 0 end
    local line = r:readLine() r:close()
    return tonumber(line) or 0
end
local function setSpeed(n) pcall(function() UIManager.getSpeedControls():SetCurrentGameSpeed(n) end) end
Events.OnTickEvenPaused.Add(function()
    if waiting and readAck() >= waiting then waiting = nil setSpeed(1) end
end)
Pz.log({ ev = "paused_ask", aiming = Pz.call(p, "isAiming"), mx = getMouseX(), my = getMouseY() })
reqSeq = reqSeq + 1
local w = getFileWriter("pzr_motion_keys.txt", true, true)
if w then w:write(reqSeq .. "|shot|m_paused\n") w:close() end
waiting = reqSeq
setSpeed(0)
while waiting do coroutine.yield() end
Pz.log({ ev = "done" })
Pz.done()
