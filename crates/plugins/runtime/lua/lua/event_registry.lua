-- pzr engine script (written for this project; not game material)
-- The registry behind `Events.<name>.Add(f)` and `Events.<name>.Remove(f)` (spec/ui/events.md E2 to E5, E7, E8).
-- Gives every event table of `Events` its `Add` and `Remove`, and returns two functions: add_event(name) makes the event
-- if it is missing, and trigger(name, ...) runs the handlers of an event and returns the errors they raised as a list of
-- { event, message, stack } triples, and whether the event had to be made.
local handlers = {}
-- The boot takes the debug library and the protected call with a handler out of the VM, so what is needed of them is kept now.
local traceback = debug.traceback
local getinfo = debug.getinfo
local xpcall = xpcall
local function with_stack(message)
	return { tostring(message), traceback("", 2) }
end

-- A handler must be a function written in Lua: a number, a table, nil or a host function is not added (E4).
local function is_lua_function(candidate)
	return type(candidate) == "function" and getinfo(candidate, "S").what ~= "C"
end

local function position_of(list, handler)
	for position = 1, #list do
		if list[position] == handler then return position end
	end
	return nil
end

local function make_event(name)
	local list = {}
	handlers[name] = list
	return {
		-- Adds at the end; the same function may be there several times (E4).
		Add = function(handler)
			if is_lua_function(handler) then list[#list + 1] = handler end
		end,
		-- Removes the first place the function is in; a function that is not there is no error (E5, quirk Q200).
		Remove = function(handler)
			local position = position_of(list, handler)
			if position then table.remove(list, position) end
		end,
	}
end

local function add_event(name)
	if Events[name] == nil then Events[name] = make_event(name) end
	return Events[name]
end

-- Runs the handlers in the order they were added, each in protected mode. The list is read again after every handler, so a handler added while
-- the event runs is run in the same pass (E4). When the handler that ran is no longer in the list the next one has moved into its place, and the loop
-- steps back one; when another handler was removed the loop does not, so a handler right after the running one is skipped when an earlier one was removed (E5).
local function trigger(name, ...)
	local errors = {}
	local list = handlers[name]
	if list == nil then
		add_event(name)
		return errors, true
	end
	local at = 1
	while at <= #list do
		local handler = list[at]
		local ok, failure = xpcall(handler, with_stack, ...)
		if not ok then errors[#errors + 1] = { name, failure[1], failure[2] } end
		if position_of(list, handler) == nil then at = at - 1 end
		at = at + 1
	end
	return errors, false
end

for name, event in pairs(Events) do
	local fresh = make_event(name)
	event.Add = fresh.Add
	event.Remove = fresh.Remove
end

-- The engine's hooks work like events: the shipped Lua adds handlers with `Hook.<Name>.Add(f)` and the engine runs them with `triggerEvent("Hook.<Name>", ...)`.
if type(Hook) == "table" then
	for _, name in ipairs({ "ContextualAction" }) do
		Hook[name] = make_event("Hook." .. name)
	end
end

return add_event, trigger
