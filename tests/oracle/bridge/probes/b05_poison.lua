-- Lua-Java bridge probe 5: does a failed call affect later calls (argument object pool)? Written for this project.
-- Calls are made in a row and recorded in a Lua table; output is written at the end (output itself uses Java calls).
local log = {}
local function rec(label, fn)
    local ok, e = pcall(fn)
    log[#log + 1] = label .. " -> " .. tostring(ok) .. " " .. tostring(e)
end
local function flush(title)
    log[#log + 1] = "-- end of " .. title
    for _, line in ipairs(log) do
        for try = 1, 6 do
            local ok = pcall(emit, line)
            if ok then break end
            if try == 6 then pcall(emit, "GAVE UP: " .. line) end
        end
    end
    log = {}
end
local al = ArrayList.new()
al:add("zero")
rec("get(0) before", function() return al:get(0) end)
rec("single failure get('1')", function() return al:get("1") end)
rec("get(0) after single failure", function() return al:get(0) end)
rec("get(0) after single failure b", function() return al:get(0) end)
flush("A: single failure only")
rec("multi failure Integer.toString('5')", function() return Integer.toString("5") end)
rec("get(0) after multi failure", function() return al:get(0) end)
rec("get(0) again", function() return al:get(0) end)
rec("single failure get('1') after multi", function() return al:get("1") end)
rec("get(0) after (1)", function() return al:get(0) end)
rec("get(0) after (2)", function() return al:get(0) end)
rec("get(0) after (3)", function() return al:get(0) end)
rec("Math.abs(-1)", function() return Math.abs(-1) end)
rec("al:size()", function() return al:size() end)
rec("al:add('y')", function() return al:add("y") end)
rec("al:set(0,'q')", function() return al:set(0, "q") end)
rec("Integer.toString(5)", function() return Integer.toString(5) end)
rec("Integer.toString(5,2)", function() return Integer.toString(5, 2) end)
flush("B: multi failure then single failure")
rec("multi failure Integer.toString('5')", function() return Integer.toString("5") end)
rec("multi failure Integer.toString('6')", function() return Integer.toString("6") end)
rec("multi failure Integer.toString('7')", function() return Integer.toString("7") end)
rec("get(0)", function() return al:get(0) end)
rec("get(0)", function() return al:get(0) end)
rec("single failure get('1')", function() return al:get("1") end)
rec("get(0)", function() return al:get(0) end)
rec("get(0)", function() return al:get(0) end)
rec("get(0)", function() return al:get(0) end)
flush("C: three multi failures then single failure")
