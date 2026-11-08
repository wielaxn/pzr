-- pzr engine script (written for this project; not game material)
local function build(seed)
	local t, n, bad = {}, 0, 0
	local r = seed
	local function rn(k) r = (r * 16807) % 2147483647 return r % k end
	for step = 1, 400 do
		local op = rn(9)
		if op <= 2 then t[#t + 1] = step n = n + 1
		elseif op == 3 then table.insert(t, step) n = n + 1
		elseif op == 4 then if n > 0 then t[#t] = nil n = n - 1 end
		elseif op == 5 then if n > 0 then table.remove(t) n = n - 1 end
		elseif op == 6 then if n > 0 then table.insert(t, 1 + rn(n), step) n = n + 1 end
		elseif op == 7 then if n > 0 then table.remove(t, 1 + rn(n)) n = n - 1 end
		else rawset(t, n + 1, step) n = n + 1 end
		if #t ~= n then bad = bad + 1 end
	end
	return bad, #t, n
end
local total = 0
for seed = 1, 60 do
	local bad, len, n = build(seed)
	if bad ~= 0 or len ~= n then return "bad " .. seed end
	total = total + len
end
local holes = {}
for i = 1, 10 do holes[i] = i end
holes[5] = nil
holes[10] = nil
rawset(holes, 30, nil)
return total .. ":" .. #holes
