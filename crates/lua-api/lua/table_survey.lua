-- pzr engine script (written for this project; not game material)
local function entries(t)
	local out = {}
	for k, v in pairs(t) do
		if type(k) == 'string' then
			out[#out + 1] = k
			out[#out + 1] = v
		end
	end
	return out
end
local function count(t)
	local n = 0
	for _ in pairs(t) do n = n + 1 end
	return n
end
return entries, count
