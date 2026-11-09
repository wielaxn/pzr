-- context: menu
-- Spec: spec/ui/events.md E1, E2. Counts the names in the Events table at the main menu (expected 275 = 263 engine names + 12 added by shared/client Lua),
-- checks that every entry has Add and Remove host functions, and lists the names sorted.
local names = {}
local bad = {}
for name, ev in pairs(Events) do
	names[#names + 1] = name
	if type(ev) ~= "table" or type(ev.Add) ~= "function" or type(ev.Remove) ~= "function" then bad[#bad + 1] = name end
end
table.sort(names)
local keys = {}
if Events.OnTick then for k, v in pairs(Events.OnTick) do keys[#keys + 1] = k .. ":" .. type(v) end end
table.sort(keys)
P.emit("events_table", { count = #names, bad = bad, onTickKeys = keys })
-- chunks of 100 names so the JSON line stays small
local chunk, n = {}, 0
for i, name in ipairs(names) do
	chunk[#chunk + 1] = name
	if #chunk == 100 or i == #names then n = n + 1 P.emit("event_names_" .. n, chunk) chunk = {} end
end
local probe = {}
for _, name in ipairs({ "OnRenderUpdate", "OnPreGameStart", "OnRainStart", "OnPostFloorSquareDraw", "OnExitVehicle", "OnForageSpot", "OnUseVehicle",
	"OnSteamWorkshopItemCreated", "onToggleSearchMode", "OnSteamServerResponded", "GrapplerLetGo", "OnPreFillInventoryContextMenuNoItems" }) do
	probe[name] = (Events[name] ~= nil)
end
P.emit("selected_names", probe)
