import time
WORDS = ("hopper", "larm", "unshot", "eta event", "Heli", "heli")

def job(S):
    S.opt("Helicopter", 4)
    S.opt("MetaEvent", 3)
    S.lua("local ok, e = pcall(function() Events.OnWorldSound.Add(function(x, y, z, r, v, src) if r >= 60 then local w = getFileWriter('pzr_bigsound.txt', true, true) "
          "w:write(string.format('%.3f %d %d %d %d %d\\n', getGameTime():getWorldAgeHours(), x, y, z, r, v)) w:close() end end) end) emit(tostring(ok))")
    S.go(10640.5, 9400.5, settle=3)
    S.census("e_start")
    off = 0
    log = S.run.cache / "server.log"
    a0 = S.age()
    S.log("events_start", age=a0, helicopter=S.get_opt("Helicopter"), meta=S.get_opt("MetaEvent"))
    S.mpd(0.5)
    snd = S.run.cache / "Lua" / "pzr_bigsound.txt"
    n_snd = 0
    while S.age() - a0 < 24 * 20:
        time.sleep(5)
        try:
            with open(log, "rb") as f:
                f.seek(off)
                data = f.read(400000)
                off += len(data)
            for line in data.decode("utf-8", "replace").splitlines():
                if any(w in line for w in WORDS) and "command entered" not in line:
                    S.log("server_log", line=line[:240], age=S.age())
        except OSError:
            pass
        if snd.exists():
            lines = snd.read_text().splitlines()
            for l in lines[n_snd:]:
                S.log("big_sound", line=l, age=S.age())
            n_snd = len(lines)
    S.mpd(90)
    S.census("e_end")
