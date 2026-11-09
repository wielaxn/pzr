-- context: menu
-- Rules I1, I18, I19: key event sequence for a tap and a hold, frame numbers, eaten release, doKeyPress(false).
local LOG, frame = {}, 0
local function add(n) return function(k) LOG[#LOG + 1] = frame .. ":" .. n .. "(" .. tostring(k) .. ")" end end
local names = { "OnKeyStartPressed", "OnKeyPressed", "OnKeyKeepPressed", "OnCustomUIKey", "OnCustomUIKeyPressed", "OnCustomUIKeyReleased" }
local handlers = {}
for _, n in ipairs(names) do handlers[n] = add(n); Events[n].Add(handlers[n]) end
local function waitFrames(n) for i = 1, n do P.wait(1); frame = frame + 1 end end
waitFrames(3)
local K = Keyboard.KEY_J
LOG = {}; P.keydown("j"); waitFrames(6); P.keyup("j"); waitFrames(3)
P.emit("hold_6_frames", { key = K, events = LOG })
LOG = {}; P.key("j"); waitFrames(4)
P.emit("tap", { key = K, events = LOG })
LOG = {}; P.keydown("j"); waitFrames(2); GameKeyboard.eatKeyPress(K); P.keyup("j"); waitFrames(3)
P.emit("eaten_release", { events = LOG })
doKeyPress(false)
LOG = {}; P.keydown("j"); waitFrames(3); P.keyup("j"); waitFrames(3)
P.emit("doKeyPress_false", { events = LOG })
doKeyPress(true)
LOG = {}; P.keydown("j"); waitFrames(2)
P.emit("during_hold_state", { isKeyDown = isKeyDown(K), wasKeyDown = wasKeyDown(K), isKeyPressed = isKeyPressed(K) })
P.keyup("j"); waitFrames(3)
LOG = {}; P.keydown("shift"); P.keydown("j"); waitFrames(2)
P.emit("shift_held", { shift = isShiftKeyDown(), ctrl = isCtrlKeyDown(), alt = isAltKeyDown() })
P.keyup("j"); P.keyup("shift"); waitFrames(3)
for n, h in pairs(handlers) do Events[n].Remove(h) end
