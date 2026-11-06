-- call depth limits with a small, fixed number of overflow events (each overflow writes a stack trace to the server log):
-- every mode is tried at its expected limit and one more, plus three repeats at the edge for the modes that were unstable.
local function plain(n) if n == 0 then return 0 end return 1 + plain(n - 1) end
local modes = {}
local function add(name, edge, make) modes[#modes + 1] = { name, edge, make } end
add("plain recursion", 992, function() return plain end)
add("through pcall", 496, function() local f; f = function(n) if n == 0 then return 0 end local ok, r = pcall(f, n - 1) if not ok then error(r, 0) end return r + 1 end return f end)
add("through __index function", 590, function() local t; t = setmetatable({}, { __index = function(_, k) if k == 0 then return 0 end return t[k - 1] + 1 end }) return function(n) return t[n] end end)
add("through __call", 992, function() local o; o = setmetatable({}, { __call = function(_, n) if n == 0 then return 0 end return o(n - 1) + 1 end }) return function(n) return o(n) end end)
add("through __add", 590, function() local mt = {}; local function mk(n) return setmetatable({ n = n }, mt) end mt.__add = function(a, b) if a.n == 0 then return 0 end return (mk(a.n - 1) + b) + 1 end return function(n) return mk(n) + mk(0) end end)
add("through __tostring", 495, function() local mt = {}; local function mk(n) return setmetatable({ n = n }, mt) end mt.__tostring = function(s) if s.n == 0 then return "0" end return tostring(mk(s.n - 1)) .. "x" end return function(n) return #tostring(mk(n)) end end)
add("through string.gsub callback", 330, function() local f; f = function(n) if n == 0 then return 0 end local r = 0 string.gsub("a", "a", function() r = f(n - 1) + 1 end) return r end return f end)
add("through table.sort comparator", 118, function() local f; f = function(n) if n == 0 then return 0 end local r = 0 table.sort({ 2, 1 }, function(a, b) r = f(n - 1) + 1 return a < b end) return r end return f end)
add("through loadstring call", 992, function() local f; f = function(n) if n == 0 then return 0 end return loadstring("local f, n = ... return f(n - 1) + 1")(f, n) end return f end)
local function short(e) return (tostring(e):gsub("java%.lang%.RuntimeException: ", ""):gsub("\n.*", "")):sub(1, 80) end
for _, m in ipairs(modes) do
    local name, edge, run = m[1], m[2], m[3]()
    local lo = pcall(run, edge - 1)
    local at = pcall(run, edge)
    local ok2, e2 = pcall(run, edge + 1)
    local again = {}
    for i = 1, 3 do again[i] = tostring((pcall(run, edge))) end
    out("D3 " .. name .. " expected_edge=" .. edge .. " (edge-1) ok=" .. tostring(lo) .. " (edge) ok=" .. tostring(at) .. " (edge+1) ok=" .. tostring(ok2) .. " err=[" .. short(e2) .. "] repeats(edge)=" .. table.concat(again, ","))
end
