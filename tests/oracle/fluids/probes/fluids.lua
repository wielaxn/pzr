-- Fluid experiment probe: the fluids_dump lines (PzrFluidsDump.lua) whose name contains one of the MARKS texts.
-- Header line sets MARKS (a list of plain texts) before this text.
local emit = ...
PzrFluidsDump.run(function(line)
    for _, m in ipairs(MARKS) do
        if string.find(line, m, 1, true) and not string.find(line, '"kind":"meta"', 1, true) then
            emit(line)
            return
        end
    end
end, "explore")
emit("done")
