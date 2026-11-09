-- context: world
-- Rules I14, I17: OnMouseMove every frame when nothing consumes (also with a stationary pointer), absent when a panel consumes; isForceCursorVisible.
local function moveTo(x, y) P.mouse(x, y + 1); P.wait(2) end   -- the game's pointer row is the host row minus one (measured, run s4)
P.wait(30)
local n = 0
local function onMove(x, y, xs, ys) n = n + 1 end
Events.OnMouseMove.Add(onMove)
local pan = ISPanel:new(100, 100, 200, 200); pan:initialise(); pan:instantiate(); pan:addToUIManager()
P.wait(3)
moveTo(640, 360); n = 0
for i = 1, 10 do P.wait(1) end
P.emit("stationary_in_world_10_frames", { onMouseMoveEvents = n, forceCursor = UIManager.isForceCursorVisible() })
moveTo(200, 200); n = 0
for i = 1, 10 do P.wait(1) end
P.emit("stationary_over_consuming_panel_10_frames", { onMouseMoveEvents = n, forceCursor = UIManager.isForceCursorVisible() })
pan.javaObject:setForceCursorVisible(true)
moveTo(640, 360)
P.emit("force_cursor_on_panel_pointer_away", { forceCursor = UIManager.isForceCursorVisible() })
pan.javaObject:setForceCursorVisible(false)
P.emit("force_cursor_off", { forceCursor = UIManager.isForceCursorVisible() })
local args = {}
local function onMove2(x, y, xs, ys) args[#args + 1] = x .. "," .. y .. "," .. xs .. "," .. ys end
Events.OnMouseMove.Add(onMove2)
moveTo(700, 400); P.wait(1)
P.emit("event_arguments", { first = args[1], last = args[#args], count = #args })
Events.OnMouseMove.Remove(onMove); Events.OnMouseMove.Remove(onMove2)
pan:removeFromUIManager()
P.wait(2)
