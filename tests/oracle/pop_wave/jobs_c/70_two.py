import time
def job(S):
    S.go(10640.5, 9400.5, settle=4)
    for k in range(4):
        S.census(f"two{k}_a0")
        b = S.run.add_bot("botB")
        S.log("second_in", k=k, x=b.x, y=b.y)
        t0 = time.time()
        for t in (3, 10, 25):
            time.sleep(max(0.0, t - (time.time() - t0)))
            S.census(f"two{k}_a_in{t}")
        S.mpd(90)
        S.walk(b.x + 300, b.y, bot=b)
        time.sleep(6)
        S.census(f"two{k}_a1")
        S.census(f"two{k}_b1", bot=b)
        b.close()
        time.sleep(8)
        S.census(f"two{k}_a2")
        S.walk(10640.5, 9400.5)
