def job(S):
    for name, x, y, away in (("P3", 10640.5, 9850.5, (250, 0)), ("P5", 10640.5, 10100.5, (250, 0))):
        S.go(x, y, settle=4)
        S.census(f"{name}_r0")
        S.indoor(f"{name}_r0")
        for k in range(1, 9):
            S.trip(f"{name}_r{k}", 0.2, away=away, clear=None, pre=False, again=0)
            S.indoor(f"{name}_r{k}_back")
