-- pzr engine script (written for this project; not game material)
local out = {}
local function add(v) out[#out + 1] = tostring(v) end
local fmt = string.format
local holes = { 1, 2, nil, 4 }
add(#holes)
local t = { 1, 2, 3 } t[2] = nil add(#t)
local u = { 1, 2, 3 } add((table.remove(u, 5))) add(#u)
add(select("#", select(0, "a")))
add(fmt("%d", 2 ^ 62)) add(fmt("%x", -1)) add(fmt("%.2f", 0.005)) add(fmt("%.0f", 2 ^ 63))
add(fmt("%q", 'a"b'))
add(table.concat({ 1, true }, ","))
add(tostring(setmetatable({}, { __tostring = function() return 5 end })))
add(tostring(5e-324))
local zero = 0 add(1 / -zero)
add(("hello"):find("l", -2))
add(("hello"):find("l", 0))
add(select("#", pcall(error)) .. tostring((pcall(error))))
local k local keys = {} keys[k] = 1 add(next(keys)) keys[zero / zero] = 1 add(keys[zero / zero])
add(_VERSION:sub(1, 6)) add(select("#", collectgarbage()))
return table.concat(out, " ")
