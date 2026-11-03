-- System colour tables (Colors): every game colour name with its rgba, and the colour-blind palette names.
local emit = ...
local function line(kind, name, c)
    emit(string.format("%s\t%s\t%.6f\t%.6f\t%.6f\t%.6f", kind, name, c:getRedFloat(), c:getGreenFloat(), c:getBlueFloat(), c:getAlphaFloat()))
end
local names = Colors.GetColorNames()
for i = 0, names:size() - 1 do
    local name = names:get(i)
    line("color", name, Colors.GetColorByName(name))
end
local cb = Colors.CB_GetColorNames()
for i = 0, cb:size() - 1 do
    local name = cb:get(i)
    line("cb", name, Colors.CB_GetColorByName(name))
end
emit("count\t" .. tostring(Colors.GetColorsCount()) .. "\t" .. tostring(Colors.CB_GetColorsCount()))
emit("done")
