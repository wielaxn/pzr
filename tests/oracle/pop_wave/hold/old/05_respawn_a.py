def job(S):
    S.walk_speed = 12.0
    b = S.ensure_bot()
    S.log("bot", phase=b.phase, x=b.x, y=b.y)
    S.opt("ZombieConfig.RedistributeHours", 0)
    S.opt("ZombieConfig.RespawnHours", 12)
    S.opt("ZombieConfig.RespawnUnseenHours", 6)
    S.opt("ZombieConfig.RespawnMultiplier", 1)
    S.go(10640.5, 9400.5, settle=4)
    S.census("start")
    for H in (49, 13, 25, 7, 37, 19, 31, 5):
        S.log("trial", R=12, U=6, M=1, H=H)
        S.trip(f"R12U6M1_H{H}", H, away=(250, 0), clear="true", pre=False, cleared=False)
