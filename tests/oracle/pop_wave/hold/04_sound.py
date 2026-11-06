import time
def job(S):
    b = S.ensure_bot()
    S.go(10640.5, 9400.5, settle=4)
    S.census("s0")
    bx, by = b.x, b.y
    for name, (dx, dy, rad, vol) in (("E", (85, 0, 100, 100)), ("W", (-85, 0, 100, 100)), ("S", (0, 55, 100, 100)), ("N", (0, -55, 100, 100)), ("C", (0, 0, 100, 100))):
        S.sound(bx + dx, by + dy, rad, vol)
        t0 = time.time()
        for k in range(4):
            time.sleep(max(0.0, 4 - (time.time() - t0) % 4))
            S.census(f"s_{name}_{k}")
        time.sleep(20)
        S.census(f"s_{name}_late")
    for cmd in ("gunshot", "gunshot", "alarm"):
        S.console(cmd, wait=2)
        for k in range(3):
            time.sleep(3)
            S.census(f"s_{cmd}_{k}")
        time.sleep(15)
        S.census(f"s_{cmd}_late")
    snd = S.run.cache / "Lua" / "pzr_sound.txt"
    S.log("sound_file", text=snd.read_text()[-1500:] if snd.exists() else None)
