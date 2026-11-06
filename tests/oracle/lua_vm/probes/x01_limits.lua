-- size and nesting limits (bisected where a limit exists)
local function bisect(ok, lo, hi)
    -- ok(n) true for lo, false for hi; returns the largest n with ok(n)
    while hi - lo > 1 do
        local mid = math.floor((lo + hi) / 2)
        if ok(mid) then lo = mid else hi = mid end
    end
    return lo
end
local function first_fail(ok, start, cap)
    local n = start
    while n <= cap do
        if not ok(n) then return n end
        n = n * 2
    end
    return nil
end
local function limit(label, ok, start, cap)
    local f = first_fail(ok, start, cap)
    if not f then out("LIMIT " .. label .. " => none up to " .. cap) return end
    local g = bisect(ok, f / 2, f)
    local _, msg = pcall(function() local a, b = ok(g + 1, true) return b end)
    out("LIMIT " .. label .. " => max_ok=" .. g .. " min_fail=" .. (g + 1) .. " msg=" .. esc(tostring(msg)))
end
local function compiles(src, wantmsg)
    local f, e = loadstring(src)
    if wantmsg then return f ~= nil, e end
    return f ~= nil
end
limit("parenthesis nesting ((((1))))", function(n, m) return compiles("return " .. string.rep("(", n) .. "1" .. string.rep(")", n), m) end, 8, 100000)
limit("table constructor nesting {{{}}}", function(n, m) return compiles("return " .. string.rep("{", n) .. string.rep("}", n), m) end, 8, 100000)
limit("function nesting", function(n, m) return compiles(string.rep("return function() ", n) .. string.rep(" end", n), m) end, 8, 100000)
limit("do-block nesting", function(n, m) return compiles(string.rep("do ", n) .. string.rep(" end", n), m) end, 8, 100000)
limit("if nesting", function(n, m) return compiles(string.rep("if true then ", n) .. string.rep(" end", n), m) end, 8, 100000)
limit("while nesting", function(n, m) return compiles(string.rep("while false do ", n) .. string.rep(" end", n), m) end, 8, 100000)
limit("unary minus chain", function(n, m) return compiles("return " .. string.rep("- ", n) .. "1", m) end, 8, 100000)
limit("not chain", function(n, m) return compiles("return " .. string.rep("not ", n) .. "1", m) end, 8, 100000)
limit("concat chain a..a..a", function(n, m) return compiles("return " .. string.rep("'a' .. ", n) .. "'a'", m) end, 8, 100000)
limit("addition chain 1+1+1", function(n, m) return compiles("return " .. string.rep("1 + ", n) .. "1", m) end, 8, 100000)
limit("power chain 2^2^2", function(n, m) return compiles("return " .. string.rep("2 ^ ", n) .. "2", m) end, 8, 100000)
limit("and chain", function(n, m) return compiles("return " .. string.rep("true and ", n) .. "true", m) end, 8, 100000)
limit("call chain f()()()", function(n, m) return compiles("local f; return f" .. string.rep("()", n), m) end, 8, 100000)
limit("index chain a.b.c", function(n, m) return compiles("local a; return a" .. string.rep(".b", n), m) end, 8, 100000)
limit("locals in one function", function(n, m) local s = {} for i = 1, n do s[i] = "local v" .. i end return compiles(table.concat(s, "\n"), m) end, 8, 4096)
limit("arguments in a call", function(n, m) local s = {} for i = 1, n do s[i] = "1" end return compiles("local f; f(" .. table.concat(s, ",") .. ")", m) end, 8, 100000)
limit("parameters of a function", function(n, m) local s = {} for i = 1, n do s[i] = "p" .. i end return compiles("local f = function(" .. table.concat(s, ",") .. ") end", m) end, 8, 100000)
limit("items in a table constructor", function(n, m) return compiles("return {" .. string.rep("1,", n) .. "}", m) end, 8, 1000000)
limit("string constants in one function", function(n, m) local s = {} for i = 1, n do s[i] = "'s" .. i .. "'" end return compiles("local t = {" .. table.concat(s, ",") .. "}", m) end, 8, 1000000)
limit("statements in a chunk", function(n, m) return compiles(string.rep("local x = 1\n", 1) .. string.rep("x = 1\n", n), m) end, 8, 1000000)
limit("source length (spaces)", function(n, m) return compiles("return 1" .. string.rep(" ", n), m) end, 1000, 2000000)
limit("string literal length", function(n, m) return compiles("return '" .. string.rep("a", n) .. "'", m) end, 1000, 2000000)
limit("varargs count unpack(t, 1, n)", function(n, m) local t = {} local ok, r = pcall(function() return select("#", unpack(t, 1, n)) end) if m then return ok, r end return ok end, 8, 1000000)
limit("select('#', ...) via string.rep args", function(n, m) local ok, r = pcall(function() return #string.rep("x", n) end) if m then return ok, r end return ok end, 1000, 4000000)
limit("table.concat of n items", function(n, m) local t = {} for i = 1, n do t[i] = "x" end local ok, r = pcall(table.concat, t) if m then return ok, r end return ok end, 1000, 1000000)
limit("string.rep length", function(n, m) local ok, r = pcall(string.rep, "ab", n) if m then return ok, r end return ok end, 1000, 4000000)
limit("array fill (t[i]=i, i=1..n)", function(n, m) local ok, r = pcall(function() local t = {} for i = 1, n do t[i] = i end return #t end) if m then return ok, r end return ok end, 1000, 2000000)
limit("string.format('%s') width", function(n, m) local ok, r = pcall(string.format, "%" .. n .. "s", "x") if m then return ok, r end return ok end, 8, 100000)
limit("capture count in pattern", function(n, m) local ok, r = pcall(string.find, string.rep("a", n), string.rep("(a)", n)) if m then return ok, r end return ok end, 8, 1000)
limit("pattern recursion (a?)*n", function(n, m) local ok, r = pcall(string.find, string.rep("a", n), string.rep("a?", n) .. string.rep("a", n)) if m then return ok, r end return ok end, 8, 20)
limit("pattern backtracking .-.-.-", function(n, m) local ok, r = pcall(string.find, string.rep("a", n), ".-b") if m then return ok, r end return ok end, 1000, 1000000)
limit("%b nesting depth", function(n, m) local ok, r = pcall(string.find, string.rep("(", n) .. string.rep(")", n), "%b()") if m then return ok, r end return ok end, 8, 1000000)
limit("string.rep count of empty", function(n, m) local ok, r = pcall(string.rep, "", n) if m then return ok, r end return ok end, 1000, 40000000)
