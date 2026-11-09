-- context: menu
-- EXPECTS ONE LUA ERROR (global triggerEvent with 5 arguments after the name; the host has overloads for 0 to 4 only).
-- Spec: spec/ui/events.md E9.
LuaEventManager.AddEvent("PzrC_ov")
local n
Events.PzrC_ov.Add(function(...) n = select("#", ...) end)
local ok4 = pcall(function() triggerEvent("PzrC_ov", 1, 2, 3, 4) end)
local n4 = n
n = nil
local ok5, err5 = pcall(function() triggerEvent("PzrC_ov", 1, 2, 3, 4, 5) end)
local n5 = n
P.emit("event_trigger_overload", { ok4 = ok4, n4 = n4, ok5 = ok5, n5 = n5, err5 = tostring(err5) })
