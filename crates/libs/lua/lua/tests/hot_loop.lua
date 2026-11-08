-- pzr engine script (written for this project; not game material)
local function work(n)
	local s, t = 0, {}
	for i = 1, n do
		s = s + (i % 7) + ((-i) % 5)
		t[#t + 1] = i * 2
	end
	local keys = {}
	for i = 1, 50 do keys['k' .. i] = i end
	local order = {}
	for k in pairs(keys) do order[#order + 1] = k end
	return s, #t, order[1] .. order[50]
end
local a, b, c = work(20000)
return a, b, c
