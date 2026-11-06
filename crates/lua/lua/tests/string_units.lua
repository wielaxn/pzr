-- pzr engine script (written for this project; not game material)
local s = '\195\169' .. '\226\130\172' .. string.char(55357, 56832) .. 'z'
local t = {}
for i = 1, 300 do
	local u = (i % 3 == 0) and 'plain' or s
	t[#t + 1] = #u + #u:sub(2, 3) + (u:byte(2) or 0) + #u:upper() + #u:lower() + #u:reverse()
end
local sum = 0
for _, v in ipairs(t) do sum = sum + v end
return sum, #s, (s:find('.', 3)), select(2, s:gsub('.', '')), #string.format('%5s', s), s:byte(1, -1)
