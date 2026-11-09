-- context: menu
-- Colour classes: constructors, ranges, clamps. Spec: textures X20. Every method call is guarded: classes differ in their getter names.
local function call(o, name)
	local f = o[name]
	if f == nil then return nil end
	local ok, v = pcall(f, o)
	if ok then return v end
	return nil
end
local function rec(tag, c)
	if c == nil then P.emit(tag, {err = true}) return end
	local d = {}
	for _, pair in ipairs({{"r", "getR"}, {"g", "getG"}, {"b", "getB"}, {"a", "getA"}, {"a2", "getAlpha"}, {"a3", "getAlphaFloat"}, {"rf", "getRedFloat"}}) do
		local v = call(c, pair[2])
		if v ~= nil then d[pair[1]] = v end
	end
	P.emit(tag, d)
end
local function try(f, ...)
	local ok, v = pcall(f, ...)
	if ok then return v end
	return nil
end
rec("color_float4", try(Color.new, 0.5, 0.25, 1.5, 2.0))
rec("color_float3", try(Color.new, 0.5, 0.25, 1.5))
rec("color_neg", try(Color.new, -1, 0.5, 0.5, -1))
rec("color_int", try(Color.new, 255, 128, 0, 255))
local ci = ColorInfo and try(ColorInfo.new) or nil
if ci then
	pcall(function() ci:set(0.1, 0.2, 0.3, 0.4) end)
	rec("colorinfo_set", ci)
	pcall(function() ci:setRGB(2, -1, 0.5) end)
	rec("colorinfo_setrgb", ci)
end
P.emit("have", {color = Color ~= nil, colorinfo = ColorInfo ~= nil, immutable = ImmutableColor ~= nil})
