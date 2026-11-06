import time
PLACES = [("Q1", 10640.5, 10620.5, 20), ("Q2", 10900.5, 10620.5, 60), ("P5", 10640.5, 10100.5, 100), ("R1", 10330.5, 9700.5, 140)]
TIMES = (3, 6, 10, 15, 25, 40)

def job(S):
    S.lua("local ok, e = pcall(function() Events.OnWorldSound.Add(function(x, y, z, r, v, src) if r >= 20 then local w = getFileWriter('pzr_sound.txt', true, true) "
          "w:write(string.format('%.3f %d %d %d %d %d\\n', getGameTime():getWorldAgeHours(), x, y, z, r, v)) w:close() end end) end) emit(tostring(ok))")
    for place, x, y, d in PLACES:
        S.go(x, y, settle=4)
        zs, ch = S.census(f"{place}_pre")
        cx = [c["cx"] for c in ch]; cy = [c["cy"] for c in ch]
        x0, x1, y0, y1 = min(cx) * 8, max(cx) * 8 + 8, min(cy) * 8, max(cy) * 8 + 8
        S.intensity(f"{place}_int", x, y, 45)
        S.log("box", place=place, x0=x0, x1=x1, y0=y0, y1=y1, d=d)
        for side, sx, sy in (("E", x1 + d, y), ("W", x0 - d, y), ("N", x, y0 - d), ("S", x, y1 + d)):
            S.sound(sx, sy, 100, 100)
            S.log("pull_trial", place=place, side=side, d=d, sx=sx, sy=sy, age=S.age())
            t0 = time.time()
            for t in TIMES:
                time.sleep(max(0.0, t - (time.time() - t0)))
                S.census(f"{place}{side}_t{t}")
            time.sleep(15)
            S.census(f"{place}{side}_end")
