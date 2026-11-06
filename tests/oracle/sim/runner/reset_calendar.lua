-- Reset module: the calendar part of the world clock. Before every case the date and the start fields go back to what the
-- server started with, then setup.date = {year, month, day} (month and day counted from 0, as the clock shows them) is applied.
-- The start options (StartYear and the rest of the sandbox group) are applied by the case itself with the steps
-- getSandboxOptions():applySettings() and getGameTime():init(); this module only undoes them for the next case.
-- It does nothing until a case uses the calendar (setup.date, or a step on the names "gt" or "sandbox") and from then on
-- before every case, so the sets of cases that never use the calendar call none of its API.
local original = nil      -- the clock's date and start fields, read just before the first case that uses the calendar
local in_use = false

local function read_original(gt)
    return { year = gt:getYear(), month = gt:getMonth(), day = gt:getDay(),
             sy = gt:getStartYear(), sm = gt:getStartMonth(), sd = gt:getStartDay(), st = gt:getStartTimeOfDay() }
end

table.insert(RESET, function(env, case)
    local uses = (case.setup and case.setup.date) or case_refers_to(case, "gt") or case_refers_to(case, "sandbox")
    if not (in_use or uses) then return end
    in_use = true
    local gt = getGameTime()
    original = original or read_original(gt)
    gt:setStartYear(original.sy); gt:setStartMonth(original.sm); gt:setStartDay(original.sd); gt:setStartTimeOfDay(original.st)
    local d = (case.setup and case.setup.date) or { year = original.year, month = original.month, day = original.day }
    gt:setYear(d.year); gt:setMonth(d.month); gt:setDay(d.day)
    env.named.gt = gt
    env.named.sandbox = getSandboxOptions()
end)
