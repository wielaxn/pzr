-- context: menu
-- EXPECTS ONE LOGGED LUA ERROR PER FIRING (the coordinator must not invalidate the run for the two lines tagged PzrC_error below).
-- Spec: spec/ui/events.md E7. A listener that raises: the other listeners still run, the firing returns normally, the failing listener stays and fails again.
LuaEventManager.AddEvent("PzrC_err")
local trace = {}
local function good(tag) return function() trace[#trace + 1] = tag end end
local bad = function() trace[#trace + 1] = "bad" error("PzrC_error expected") end
Events.PzrC_err.Add(good("g1"))
Events.PzrC_err.Add(bad)
Events.PzrC_err.Add(good("g2"))
local ok1 = pcall(function() triggerEvent("PzrC_err") end)
local first = trace
trace = {}
local ok2 = pcall(function() triggerEvent("PzrC_err") end)
P.emit("event_error_listener", { first_ok = ok1, first = first, second_ok = ok2, second = trace })
