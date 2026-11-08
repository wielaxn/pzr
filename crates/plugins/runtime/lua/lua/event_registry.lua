-- pzr engine script (written for this project; not game material)
-- The registry behind `Events.<name>.Add(f)` and `Events.<name>.Remove(f)`: handlers run in the order they were added.
-- Gives every event table of `Events` its `Add` and `Remove`, and returns two functions: add_event(name) makes the event
-- if it is missing, and trigger(name, ...) runs the handlers of an event and returns the errors they raised as a list of
-- { event, message } pairs.
local handlers = {}

local function make_event(name)
	local list = {}
	handlers[name] = list
	return {
		Add = function(handler)
			list[#list + 1] = handler
		end,
		Remove = function(handler)
			for position = 1, #list do
				if list[position] == handler then
					table.remove(list, position)
					return
				end
			end
		end,
	}
end

local function add_event(name)
	if Events[name] == nil then Events[name] = make_event(name) end
	return Events[name]
end

local function trigger(name, ...)
	local errors = {}
	local list = handlers[name]
	if list == nil then return errors end
	local snapshot = {}
	for position = 1, #list do snapshot[position] = list[position] end
	for position = 1, #snapshot do
		local ok, message = pcall(snapshot[position], ...)
		if not ok then errors[#errors + 1] = { name, tostring(message) } end
	end
	return errors
end

for name, event in pairs(Events) do
	local fresh = make_event(name)
	event.Add = fresh.Add
	event.Remove = fresh.Remove
end

return add_event, trigger
