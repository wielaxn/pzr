HOME = (10640.5, 9400.5)
def job(S):
    S.go(*HOME, settle=4)
    for target in (0.0, 3.0, 6.0, 9.0, 1.5, 4.5, 7.5, 10.5):
        a = S.age()
        wait = (target - (a % 12.0)) % 12.0
        if wait > 0.05:
            S.stay(wait)
        S.log("trial", phase_target=target, age_start=S.age())
        S.trip(f"F{target}", 13, away=(250, 0), clear="true", pre=False, cleared=False, again=0)
