local function byName(name)
    local out = {}
    for k, v in pairs(__classmetatables) do if tostring(k) == name then out[#out+1] = v end end
    return out
end
T("count Vector entries", function() return #byName("class java.util.Vector") end)
T("Vector mt", function() local m = byName("class java.util.Vector")[1] return m end)
T("Vector mt.__index", function() local m = byName("class java.util.Vector")[1] return m.__index end)
T("Vector mt.__index[0]", function() local m = byName("class java.util.Vector")[1] return m.__index[0] end)
T("Vector mt.__index[1]", function() local m = byName("class java.util.Vector")[1] return m.__index[1] end)
T("# Vector mt.__index", function() local m = byName("class java.util.Vector")[1] return #m.__index end)
T("pairs Vector mt", function() local m = byName("class java.util.Vector")[1] local o = {} for k, v in pairs(m) do o[#o+1] = tostring(k) .. "=" .. tostring(v) end return table.concat(o, ";") end)
T("Stack mt.__index type", function() local m = byName("class java.util.Stack")[1] return type(m.__index), m.__index end)
T("all __classmetatables index type counts", function()
    local n = {}
    for k, v in pairs(__classmetatables) do local t = type(v.__index) n[t] = (n[t] or 0) + 1 end
    local o = {} for k, c in pairs(n) do o[#o + 1] = k .. "=" .. c end
    return table.concat(o, ";")
end)
T("non-table index classes", function()
    local o = {}
    for k, v in pairs(__classmetatables) do if type(v.__index) ~= "table" then o[#o + 1] = tostring(k) end end
    return table.concat(o, ";")
end)
