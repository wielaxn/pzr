-- Lua-Java bridge probe 18: what happens when a data-script callback name resolves to nothing. Written for this project.
-- Item scripts name functions in fields such as OnBreak; one shipped name has no function behind it. Here items are
-- broken with a spy installed (existing name), without any function (missing name) and with a function added later.
local rawemit = emit
local function emit(line)
    for _ = 1, 8 do if pcall(rawemit, line) then return end end
end
local function describe(v)
    if v == nil then return "nil" end
    local t = type(v)
    if t == "userdata" then return "userdata:" .. tostring(v) end
    return t
end
local calls = {}
local function spy(tag)
    return function(...)
        local n = select("#", ...)
        local parts = {}
        for i = 1, n do parts[#parts + 1] = describe((select(i, ...))) end
        calls[#calls + 1] = tag .. "(" .. table.concat(parts, ",") .. ")"
    end
end
local function run(label, fn)
    calls = {}
    local ok, a, b = pcall(fn)
    emit(label .. " => pcall=" .. tostring(ok) .. " r1=" .. tostring(a) .. " r2=" .. tostring(b) .. " spycalls=[" .. table.concat(calls, "; ") .. "]")
end
-- existing callback with a spy in front
local orig = OnBreak.FieldHockeyStick
OnBreak.FieldHockeyStick = spy("FieldHockeyStick")
emit("script names: " .. tostring(instanceItem("Base.FieldHockeyStick"):getOnBreak()) .. " | " .. tostring(instanceItem("Base.FieldHockeyStick_Nails"):getOnBreak()))
emit("OnBreak.FieldHockeyStick_Nails type before: " .. type(OnBreak.FieldHockeyStick_Nails))
local good = instanceItem("Base.FieldHockeyStick")
run("A existing: condition before", function() return good:getCondition() end)
run("A existing: setCondition(0)", function() return good:setCondition(0) end)
run("A existing: condition after", function() return good:getCondition(), good:isBroken() end)
local good2 = instanceItem("Base.FieldHockeyStick")
OnBreak.FieldHockeyStick = orig
-- missing callback
local bad = instanceItem("Base.FieldHockeyStick_Nails")
run("B missing: setCondition(0)", function() return bad:setCondition(0) end)
run("B missing: condition after", function() return bad:getCondition(), bad:isBroken() end)
run("B missing: broken again, setCondition(0) twice", function() bad:setCondition(5); bad:setCondition(0); return bad:getCondition() end)
print("PZR-MARK-B-DONE")
emit("OnBreak.FieldHockeyStick_Nails type after: " .. type(OnBreak.FieldHockeyStick_Nails))
-- the function appears later: is the name looked up when the item breaks?
local function broken(name) local it = instanceItem("Base.FieldHockeyStick_Nails"); return it end
OnBreak.FieldHockeyStick_Nails = spy("Nails-added")
run("C added later: setCondition(0)", function() return broken():setCondition(0) end)
OnBreak.FieldHockeyStick_Nails = nil
run("D removed again: setCondition(0)", function() return broken():setCondition(0) end)
print("PZR-MARK-D-DONE")
OnBreak.FieldHockeyStick_Nails = function() error("callback boom") end
run("E erroring callback: setCondition(0)", function() return broken():setCondition(0) end)
run("E2 code after the erroring callback still runs", function() local it = broken(); it:setCondition(0); return "reached", it:getCondition() end)
print("PZR-MARK-E-DONE")
OnBreak.FieldHockeyStick_Nails = nil
-- the name table itself replaced by a non-table
local saved = OnBreak
OnBreak = nil
run("F OnBreak global nil: setCondition(0)", function() return broken():setCondition(0) end)
OnBreak = 5
run("F2 OnBreak global number: setCondition(0)", function() return broken():setCondition(0) end)
OnBreak = saved
-- an item with no OnBreak field
run("G item without OnBreak: setCondition(0)", function() local it = instanceItem("Base.Axe"); return it:setCondition(0), it:getOnBreak() end)
OnBreak.FieldHockeyStick_Nails = "notafunction"
run("H name resolves to a string: setCondition(0)", function() return broken():setCondition(0) end)
print("PZR-MARK-H-DONE")
OnBreak.FieldHockeyStick_Nails = nil
emit("done")
