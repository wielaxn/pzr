-- pzr engine script (written for this project; not game material)
local out = {}
out[#out + 1] = tostring(1e14)
out[#out + 1] = tostring(0.1 + 0.2)
out[#out + 1] = tostring((-7 % 3) == -1 and (7 % -3) == 1 and (-6.5 % 2) == -0.5)
local t = {}
t.zeta = 1 t.alpha = 2 t.mid = 3 t[10] = 4 t.beta = 5
local order = {}
for k in pairs(t) do order[#order + 1] = tostring(k) end
out[#out + 1] = table.concat(order, ",")
return table.concat(out, " ")
