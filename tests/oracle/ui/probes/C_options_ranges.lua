-- context: menu
-- Spec: spec/ui/options.md O3 (out-of-range values are rejected, not clamped; an invalid enum text is rejected). The engine logs lines starting
-- "ERROR: IntegerConfigOption.setValue()" for these calls; they are log lines, not Lua errors. The probe restores every option.
local core = getCore()
local function call(name, ...)
	local f = core[name]
	if f == nil then return "MISSING" end
	local ok, v = pcall(f, core, ...)
	if ok then return v end
	return "ERR"
end
local cases = {
	{ "getOptionBloodDecals", "setOptionBloodDecals", { 11, -1, 10, 0, 5.9 } },
	{ "getOptionFontSize", "setOptionFontSize", { 7, 0, 6, 1 } },
	{ "getOptionClockFormat", "setOptionClockFormat", { 3, 0 } },
	{ "getOptionTooltipFont", "setOptionTooltipFont", { "Huge", "small", "Large" } },
	{ "getOptionChatFadeTime", "setOptionChatFadeTime", { 10.5, -0.5, 10.0 } },
	{ "getOptionUIRenderFPS", "setOptionUIRenderFPS", { 9, 121, 10, 120 } },
}
local res = {}
for _, c in ipairs(cases) do
	local orig = call(c[1])
	local row = { c[1], tostring(orig) }
	for _, v in ipairs(c[3]) do
		call(c[2], v)
		row[#row + 1] = tostring(v) .. "->" .. tostring(call(c[1]))
	end
	call(c[2], orig)
	row[#row + 1] = "restored=" .. tostring(call(c[1]))
	res[#res + 1] = row
end
P.emit("options_ranges", res)
