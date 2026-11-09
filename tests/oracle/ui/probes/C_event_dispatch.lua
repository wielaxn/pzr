-- context: menu
-- Spec: spec/ui/events.md E3 to E9. Dispatch rules on a custom event: Add/Remove semantics, duplicates, order, adding and removing during dispatch,
-- non-function Add, unknown names, AddEvent twice, triggerEvent with 0 to 4 arguments (global) and 1 to 8 (LuaEventManager). No listener raises an error.
local function try(f, ...) local ok, v = pcall(f, ...) if ok then return v end return "ERR" end
local out = {}
local function rec(k, v) out[k] = v end
LuaEventManager.AddEvent("PzrC_test")
rec("event_exists", Events.PzrC_test ~= nil)
rec("keys", (function() local t = {} for k, v in pairs(Events.PzrC_test) do t[#t + 1] = k .. ":" .. type(v) end table.sort(t) return t end)())
local ev = Events.PzrC_test
local trace = {}
local function mk(tag) return function(...) trace[#trace + 1] = tag .. ":" .. select("#", ...) end end
local A, B, C = mk("A"), mk("B"), mk("C")
-- order and duplicates
ev.Add(A) ev.Add(B) ev.Add(A) ev.Add(C)
trace = {} triggerEvent("PzrC_test")
rec("order_dup", trace)
-- remove removes the first occurrence only
ev.Remove(A)
trace = {} triggerEvent("PzrC_test")
rec("after_remove_first", trace)
ev.Remove(A) ev.Remove(B) ev.Remove(C) ev.Remove(C)
trace = {} triggerEvent("PzrC_test")
rec("after_remove_all", trace)
-- AddEvent twice keeps listeners
ev.Add(A) LuaEventManager.AddEvent("PzrC_test")
trace = {} triggerEvent("PzrC_test")
rec("after_second_AddEvent", trace)
ev.Remove(A)
-- non-function Add is ignored without error
rec("add_nil", (pcall(function() ev.Add(nil) end)))
rec("add_table", (pcall(function() ev.Add({}) end)))
rec("add_number", (pcall(function() ev.Add(5) end)))
rec("add_string", (pcall(function() ev.Add("x") end)))
rec("add_hostfunction", (pcall(function() ev.Add(print) end)))
trace = {} triggerEvent("PzrC_test")
rec("after_nonfunction_adds", trace)
-- add during dispatch: the new listener runs in the same dispatch
local added = mk("N")
local adder
adder = function() trace[#trace + 1] = "adder" ev.Remove(adder) ev.Add(added) end
ev.Add(adder) ev.Add(A)
trace = {} triggerEvent("PzrC_test")
rec("add_during_dispatch", trace)
ev.Remove(A) ev.Remove(added)
-- remove self during dispatch: the next one still runs
local selfRemover
selfRemover = function() trace[#trace + 1] = "S" ev.Remove(selfRemover) end
ev.Add(selfRemover) ev.Add(A) ev.Add(B)
trace = {} triggerEvent("PzrC_test")
rec("remove_self", trace)
ev.Remove(A) ev.Remove(B)
-- remove an earlier listener during dispatch: expect the listener after the current one to be skipped
local first = mk("F")
local remEarlier = function() trace[#trace + 1] = "R" ev.Remove(first) end
ev.Add(first) ev.Add(remEarlier) ev.Add(A) ev.Add(B)
trace = {} triggerEvent("PzrC_test")
rec("remove_earlier", trace)
trace = {} triggerEvent("PzrC_test")
rec("remove_earlier_second_pass", trace)
ev.Remove(remEarlier) ev.Remove(A) ev.Remove(B)
-- argument counts, global triggerEvent 0..4 and LuaEventManager.triggerEvent 1..8 (the name is not counted)
local seen = {}
local counter = function(...) seen[#seen + 1] = select("#", ...) end
ev.Add(counter)
rec("global_0_to_4", (function()
	local r = {}
	seen = {}
	triggerEvent("PzrC_test") triggerEvent("PzrC_test", 1) triggerEvent("PzrC_test", 1, 2) triggerEvent("PzrC_test", 1, 2, 3) triggerEvent("PzrC_test", 1, 2, 3, 4)
	for i = 1, #seen do r[i] = seen[i] end
	return r
end)())
seen = {}
for n = 0, 8 do
	local args = {}
	for i = 1, n do args[i] = i end
	local ok = pcall(function() LuaEventManager.triggerEvent("PzrC_test", unpack(args)) end)
	if not ok then seen[#seen + 1] = "ERR" .. n end
end
rec("manager_0_to_8", seen)
-- values: nil, boolean, string, table, number reach the listener unchanged
local got
ev.Remove(counter)
local vals = function(a, b, c, d, e) got = { type(a), type(b), type(c), type(d), tostring(a), tostring(e) } end
ev.Add(vals)
triggerEvent("PzrC_test", 7, true, "s", { 1 })
rec("types", got)
ev.Remove(vals)
-- unknown name: Events.<name> is nil, triggerEvent creates it, and nothing runs
rec("unknown_before", Events.PzrC_unknown == nil)
triggerEvent("PzrC_unknown")
rec("unknown_after", Events.PzrC_unknown ~= nil)
-- same table passed to every listener
local seenT = {}
local l1 = function(t) t.x = 1 end
local l2 = function(t) seenT[#seenT + 1] = tostring(t.x) end
ev.Add(l1) ev.Add(l2)
triggerEvent("PzrC_test", {})
rec("shared_table", seenT)
ev.Remove(l1) ev.Remove(l2)
P.emit("event_dispatch", out)
