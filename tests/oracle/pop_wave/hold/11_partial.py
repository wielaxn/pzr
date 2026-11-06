HOME = (10640.5, 9400.5)
def job(S):
    S.go(*HOME, settle=4)
    # a full area first (wait for the refill to be real again: the area is whatever the last trip left)
    for tag, cond in (("west_half", "z:getX() < 10656"), ("random_half", "ZombRand(2) == 0"), ("north_third", "z:getY() < 9387")):
        S.log("trial", tag=tag, cond=cond)
        S.trip(f"P_{tag}", 49, away=(250, 0), clear=cond, pre=True, cleared=True, again=0)
        # refill the area to its full state again: stay away long enough, then look
        S.stay(0.2)
