-- errors raised inside a coroutine body; every numbered call is meant to be run alone (isolate.sh) because the host script may stop.
local co = coroutine
local function errbody() error("boom") end
local function view(...)
    local t = {}
    for i = 1, select("#", ...) do t[#t + 1] = tostring((select(i, ...))) end
    return "n=" .. select("#", ...) .. " " .. table.concat(t, " | ")
end
-- depth of pcall levels between the error and the first catch that works
T("1 pcall level (T only), resume non-tail", function() local c = co.create(errbody); local a, b = co.resume(c); return "survived", tostring(a), tostring(b) end)
T("2 pcall levels, resume non-tail", function()
    local r = { pcall(function() local c = co.create(errbody); local a, b = co.resume(c); return "survived", tostring(a), tostring(b) end) }
    return "level2 returned", view(unpack(r)) end)
T("3 pcall levels, resume non-tail", function()
    local r = { pcall(function() local r2 = { pcall(function() local c = co.create(errbody); local a, b = co.resume(c); return "survived", tostring(a), tostring(b) end) }
        return "level2 returned", view(unpack(r2)) end) }
    return "level3 returned", view(unpack(r)) end)
T("4 pcall levels, resume non-tail", function()
    local r = { pcall(function() local r3 = { pcall(function() local r2 = { pcall(function() local c = co.create(errbody); local a, b = co.resume(c); return "survived", tostring(a), tostring(b) end) }
        return "level2 returned", view(unpack(r2)) end) }
        return "level3 returned", view(unpack(r3)) end) }
    return "level4 returned", view(unpack(r)) end)
T("3 pcall levels, then use coroutines again", function()
    local r = { pcall(function() local r2 = { pcall(function() local c = co.create(errbody); local a, b = co.resume(c); return "survived" end) }
        return "level2", view(unpack(r2)) end) }
    local c2 = co.create(function(x) local y = co.yield(x + 1) return y * 2 end)
    local a1, b1 = co.resume(c2, 1)
    local a2, b2 = co.resume(c2, 5)
    return view(unpack(r)), "later", tostring(a1), tostring(b1), tostring(a2), tostring(b2), co.status(c2) end)
T("3 pcall levels, then pcall(error)", function()
    local r = { pcall(function() local r2 = { pcall(function() local c = co.create(errbody); local a, b = co.resume(c); return "survived" end) }
        return "level2", view(unpack(r2)) end) }
    local ok, e = pcall(error, "after")
    return view(unpack(r)), "later", tostring(ok), tostring(e) end)
T("status of the failed coroutine after catch", function()
    local c = co.create(errbody)
    local r = { pcall(function() local r2 = { pcall(function() co.resume(c) end) } return "l2", view(unpack(r2)) end) }
    return view(unpack(r)), co.status(c) end)
T("resume failed coroutine again after catch", function()
    local c = co.create(errbody)
    pcall(function() pcall(function() co.resume(c) end) end)
    local ok, a, b = pcall(co.resume, c)
    return tostring(ok), tostring(a), tostring(b) end)
T("pcall inside the body catches its own error", function()
    local c = co.create(function() local ok, e = pcall(error, "inner") co.yield(tostring(ok), tostring(e)) return "end" end)
    return co.resume(c) end)
T("pcall of a function that errors inside the body", function()
    local c = co.create(function() local ok, e = pcall(function() error("inner2") end) return tostring(ok), tostring(e) end)
    return co.resume(c) end)
T("pcall(runtime error) inside the body", function()
    local c = co.create(function() local ok, e = pcall(function() local x; return x.y end) return tostring(ok), tostring(e) end)
    return co.resume(c) end)
T("second resume errors", function()
    local c = co.create(function() co.yield(1) error("late") end)
    local a, b = co.resume(c)
    local r = { pcall(function() return co.resume(c) end) }
    return tostring(a), tostring(b), view(unpack(r)) end)
T("runtime error in body (index nil), 2 levels", function()
    local r = { pcall(function() local c = co.create(function() local x; return x.y end) local a, b = co.resume(c) return "survived", tostring(a), tostring(b) end) }
    return view(unpack(r)) end)
T("runtime error in body, call native first", function()
    local r = { pcall(function() local c = co.create(function() local n = select("#", 1, 2) local x; return x.y end) local a, b = co.resume(c) return "survived", tostring(a), tostring(b) end) }
    return view(unpack(r)) end)
T("wrap with erroring body, 2 levels", function()
    local r = { pcall(function() local f = co.wrap(errbody) local a, b = pcall(f) return "survived", tostring(a), tostring(b) end) }
    return view(unpack(r)) end)
T("wrap with erroring body, 3 levels", function()
    local r = { pcall(function() local r2 = { pcall(function() local f = co.wrap(errbody) f() return "survived" end) } return "l2", view(unpack(r2)) end) }
    return view(unpack(r)) end)
T("wrap erroring body, 4 levels", function()
    local r = { pcall(function() local r3 = { pcall(function() local r2 = { pcall(function() local f = co.wrap(errbody) f() return "survived" end) } return "l2", view(unpack(r2)) end) } return "l3", view(unpack(r3)) end) }
    return view(unpack(r)) end)
T("error in coroutine inside a gsub callback", function()
    local r = { pcall(function() return (string.gsub("a", "a", function() local c = co.create(errbody) local a, b = co.resume(c) return "x" end)) end) }
    return view(unpack(r)) end)
T("body returns native call (tail)", function() local c = co.create(function() return select("#", 1, 2, 3) end) return co.resume(c) end)
T("body returns native call (non-tail)", function() local c = co.create(function() local n = select("#", 1, 2, 3) return n end) return co.resume(c) end)
T("body returns Lua function call (tail)", function() local function g() return 42 end local c = co.create(function() return g() end) return co.resume(c) end)
T("body returns native call (tail) after a yield", function() local c = co.create(function() co.yield(1) return select("#", 1, 2) end) local a = co.resume(c) return co.resume(c) end)
T("body is a native function", function() return pcall(co.create, print) end)
T("body returns tostring (tail)", function() local c = co.create(function() return tostring(5) end) return co.resume(c) end)
T("body returns math.floor (tail)", function() local c = co.create(function() return math.floor(5.5) end) return co.resume(c) end)
T("body returns coroutine.status (tail)", function() local c; c = co.create(function() return co.status(c) end) return co.resume(c) end)
T("body returns coroutine.running (tail)", function() local c = co.create(function() return co.running() end) return co.resume(c) end)
T("body returns coroutine.yield (tail)", function() local c = co.create(function() return co.yield(7) end) local a, b = co.resume(c) return a, b, co.status(c) end)
T("body returns native, nested in Lua function", function() local c = co.create(function() local function g() return select("#", 1) end return g() end) return co.resume(c) end)
T("body returns unpack (tail)", function() local c = co.create(function() return unpack({ 1, 2, 3 }) end) return co.resume(c) end)
T("resume self", function() local c; c = co.create(function() local a, b = co.resume(c) return tostring(a), tostring(b) end) return co.resume(c) end)
T("resume the resumer (status normal)", function()
    local outer; outer = co.create(function() local inner = co.create(function() local a, b = co.resume(outer) return tostring(a), tostring(b) end) return co.resume(inner) end)
    return co.resume(outer) end)
