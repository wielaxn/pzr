-- context: menu
-- WrapText cases. Spec: fonts-and-text F15.
local tm = getTextManager()
local function try(f, ...)
	local ok, v = pcall(f, ...)
	if ok then return v end
	return "ERR"
end
local cases = {
	{"short fits", 400}, {"the quick brown fox jumps over the lazy dog", 120}, {"the quick brown fox jumps over the lazy dog", 60},
	{"Supercalifragilisticexpialidocious word", 70}, {"Supercalifragilisticexpialidocious", 70}, {"a b c d e f g h", 20},
	{"line one\nline two is a little bit longer\n\n", 100}, {"trailing\n\n\n", 100}, {"", 100}, {"\n", 100}, {"x\r\ny\r\nz", 100},
	{"double  space  words in a long enough sentence to wrap", 90}, {"one two three four five six seven eight nine ten", 80},
}
for i, c in ipairs(cases) do
	local out = try(tm.WrapText, tm, UIFont.Small, c[1], c[2])
	P.emit("wrap", {i = i, input = c[1], width = c[2], output = out, lines = (out == "ERR") and -1 or select(2, string.gsub(out, "\n", "\n")) + 1})
end
local text = "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi omicron pi rho sigma tau upsilon"
for _, ml in ipairs({1, 2, 3}) do
	for _, suf in ipairs({"...", "[more]", ""}) do
		local out = try(tm.WrapText, tm, UIFont.Small, text, 150, ml, suf)
		P.emit("wrap_max", {maxLines = ml, suffix = suf, output = out})
	end
end
