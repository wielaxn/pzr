-- last digits of the math functions: for each function and input, the input and result as tostring (round-trip text of the double)
-- plus the %.17g, %.15g, %.16g and %.17f forms of the result and the concatenation form
local values = { 1, 2, 0.5, 10, 1e-5, 1e5, math.exp(1), math.pi, -1, -2, -0.5, -10, -math.pi, 1e10, 1e15, 1e22, 1e-10,
    0, 0.1, 0.2, 0.25, 0.3, 0.7, 0.9, 1.5, 3, 4, 5, 6, 7, 8, 9, 16, 20, 50, 100, 1000, 123.456, 0.001, 12345.6789, 1e-3, 3.14,
    math.pi / 2, math.pi / 4, math.pi / 6, math.pi / 3, 2 * math.pi, 3 * math.pi / 2, 0.999999, 1.000001, 2.5, 0.75, 6.02e23, -3.5, -100, 17, 255, 0.05 }
local unit = { 0, 0.1, 0.25, 0.5, 0.75, 0.9, 0.99, 1, -0.1, -0.5, -0.9, -1, 0.3, 0.6, 0.123456789, 1e-5 }
local fns1 = { "sin", "cos", "tan", "exp", "log", "atan", "sqrt", "floor", "ceil", "asin", "acos", "sinh", "cosh", "tanh", "log10", "deg", "rad", "abs", "cbrt" }
local function fmt(f, x)
    if type(x) == "number" and x ~= 0 and (math.abs(x) < 1e-12 or math.abs(x) > 1e25) then return "SKIPPED" end
    local ok, s = pcall(string.format, f, x) return ok and s or "ERR" end
local function row(name, ...)
    local fn = math[name]
    local args = { ... }
    local ins = {}
    for i = 1, #args do ins[i] = tostring(args[i]) end
    if fn == nil then out("M " .. name .. " " .. table.concat(ins, " ") .. " MISSING") return end
    local ok, r = pcall(fn, ...)
    if not ok then out("M " .. name .. " " .. table.concat(ins, " ") .. " ERR") return end
    out("M " .. name .. " " .. table.concat(ins, " ") .. " | " .. tostring(r) .. " | " .. fmt("%.17g", r) .. " | " .. fmt("%.15g", r)
        .. " | " .. fmt("%.16g", r) .. " | " .. fmt("%.17f", r) .. " | " .. (type(r) == "number" and ("" .. r) or "?"))
end
for _, name in ipairs(fns1) do
    for _, x in ipairs(values) do
        if (name ~= "asin" and name ~= "acos") then row(name, x) end
    end
end
for _, name in ipairs({ "asin", "acos" }) do for _, x in ipairs(unit) do row(name, x) end end
for _, x in ipairs(unit) do row("atan", x) end
local pairsXY = {}
for _, x in ipairs({ 1, 2, 0.5, 10, -1, -2, 0, 3, 100, 0.1, math.pi, 7, -7.5, 1e5, 2.5 }) do
    for _, y in ipairs({ 1, 2, 0.5, 3, -1, -2, 10, 0.1, 7, 0, 1e-5, 100 }) do pairsXY[#pairsXY + 1] = { x, y } end
end
for _, name in ipairs({ "atan2", "pow", "fmod", "ldexp" }) do
    for _, p in ipairs(pairsXY) do row(name, p[1], p[2]) end
end
-- the ^ operator
for _, p in ipairs(pairsXY) do
    local ok, r = pcall(function() return p[1] ^ p[2] end)
    out("P " .. tostring(p[1]) .. " " .. tostring(p[2]) .. " | " .. (ok and tostring(r) or "ERR"))
end
-- members of math and the constants
local names = {}
for k in pairs(math) do names[#names + 1] = k end
table.sort(names)
out("MEMBERS " .. table.concat(names, ","))
out("CONST pi=" .. tostring(math.pi) .. " huge=" .. tostring(math.huge) .. " exp1=" .. tostring(math.exp(1)))
out("CONST pi %.17g=" .. string.format("%.17g", math.pi) .. " e %.17g=" .. string.format("%.17g", math.exp(1)))
