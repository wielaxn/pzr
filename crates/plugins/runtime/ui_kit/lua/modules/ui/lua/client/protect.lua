-- pzr engine script (written for this project; not game material)
-- Errors stay inside the widget (spec/ui/debug-framework.md DF7): a draw or a handler runs in a protected call, a raise is logged once for each call
-- site with the window and widget, kept in a list of the last errors with a count, and the game goes on.

local ui = pzr.ui

local LAST_ERRORS = 40

ui.errors = { count = 0, list = {}, seen = {} }

local function record(where, message)
	local errors = ui.errors
	errors.count = errors.count + 1
	local key = where .. "|" .. message
	if errors.seen[key] then return end
	errors.seen[key] = true
	errors.list[#errors.list + 1] = { where = where, message = message }
	if #errors.list > LAST_ERRORS then table.remove(errors.list, 1) end
	print("pzr.ui: error in " .. where .. ": " .. message)
end

--- Calls `fn` with the arguments; a raise is recorded against `where` (a window and widget name) and answers false.
function ui.protect(where, fn, ...)
	local ok, result = pcall(fn, ...)
	if not ok then
		record(where, tostring(result))
		return false
	end
	return true, result
end

--- Forgets the errors (the error list's Clear).
function ui.clear_errors()
	ui.errors = { count = 0, list = {}, seen = {} }
end
