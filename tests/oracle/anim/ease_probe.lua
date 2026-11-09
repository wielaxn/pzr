-- Experiment: the game's own weight ease function (PZMath.lerpFunc_EaseOutInQuad) at 21 points, for spec/render/animation-clips.md AC13.
local emit = ...
for i = 0, 20 do
    local x = i / 20
    local ok, v = pcall(function() return PZMath.lerpFunc_EaseOutInQuad(x) end)
    emit(string.format("ease %.4f %s", x, ok and string.format("%.7f", v) or ("ERR " .. tostring(v))))
end
