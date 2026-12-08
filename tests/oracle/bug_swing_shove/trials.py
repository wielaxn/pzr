"""The trials of BUG-DOUBLE-SWING and BUG-SHOVE-LOOK: one list for both sides (ours: `ours_run.py`, the stock: `stock_suite.lua` made by `make_stock_trials.py`).

A trial is a name, the item in the hands (`Base.Plunger`, `Base.Pan`, `Base.BaseballBat:both` for both hands, or none), the place (the open field of the weapon probes), and timed steps
in UPDATES from the trial's start (60 a second): `[update, "key", NAME, 1|0]`, `[update, "move", X, Y]` (the pointer, window pixels) and
`[update, "button", N, 1|0]` (1 left: the attack click; 3 right: the aim input). Key names: `shift` (run), `s` and `a` (the character walks south: S and A together),
`p` (the camera pan key, bound to P on both sides), `space` (the shove key), `ctrl` (the aim key). Both sides send REAL input events (xdotool on a private display), so a
step lands within a few updates of its time, not on it: every run records the update each step was asked at and the update it was answered at.
"""

RUN_FROM = 0
AIM_AT = 90       # the aim input (or the camera pan key) goes down this many updates after the run starts
POINTER = (900, 300)   # window pixels: right of and above the middle of a 1280 by 720 window
END_TAIL = 150     # updates watched after the last step
OPEN_FIELD = (10690.5, 9377.5)   # the open ground south of the scene start of the player-motion harness (tools/parity/player_motion/scripts.py START); the walk goes south

RUN_KEYS = ("shift", "s", "a")
PAN_KEY = "F8"   # the camera pan key on both sides (not P: the stock binds P to the clothing protection panel, which opens and then takes the mouse)


def run_steps(pan, aim_at=AIM_AT):
    """Runs south, the pointer is moved, then the camera input goes down: `pan` is `"aim"` (right button), `"key"` (the pan key) or `"ctrl"` (the aim key)."""
    steps = [[RUN_FROM, "key", k, 1] for k in RUN_KEYS]
    steps.append([aim_at - 6, "move", *POINTER])
    steps.append(pan_step(pan, aim_at, 1))
    return steps


def pan_step(pan, at, down):
    if pan == "aim":
        return [at, "button", 3, down]
    if pan == "key":
        return [at, "key", PAN_KEY, down]
    return [at, "key", "ctrl", down]


def stop_steps(at):
    return [[at, "key", k, 0] for k in RUN_KEYS]


def swing_trial(name, item, pan, click_after, stop_after_click, release_after_stop, release_first=False, aim_at=AIM_AT, hold=4):
    """The owner's steps: run, hold the pan input, click once while it is held, stop running, let the pan input go.

    `release_first`: the pan input goes up `release_after_stop` updates BEFORE the run stops instead of after.
    """
    click = aim_at + click_after
    steps = run_steps(pan, aim_at)
    steps.append([click, "button", 1, 1])
    steps.append([click + hold, "button", 1, 0])
    stop = click + stop_after_click
    if release_first:
        steps.append(pan_step(pan, stop, 0))
        steps += stop_steps(stop + release_after_stop)
        last = stop + release_after_stop
    else:
        steps += stop_steps(stop)
        steps.append(pan_step(pan, stop + release_after_stop, 0))
        last = stop + release_after_stop
    last = max(last, click + hold)
    return {"name": name, "item": item, "start": OPEN_FIELD, "steps": steps, "updates": last + END_TAIL}


def click_before_pan_trial(name, item, pan, click_before_aim, stop_after_aim, release_after_stop):
    """Run south, click once while running with NO camera input held (`click_before_aim` updates before the pan input goes down), then pan, stop, let the pan go."""
    steps = run_steps(pan)
    click = AIM_AT - click_before_aim
    steps.append([click, "button", 1, 1])
    steps.append([click + 4, "button", 1, 0])
    stop = AIM_AT + stop_after_aim
    steps += stop_steps(stop)
    steps.append(pan_step(pan, stop + release_after_stop, 0))
    return {"name": name, "item": item, "start": OPEN_FIELD, "steps": steps, "updates": stop + release_after_stop + END_TAIL}


def hold_trial(name, item, pan, hold, running):
    """The click button held for `hold` updates with the pan input held, standing or running (does a held click repeat the swing?)."""
    if running:
        return swing_trial(name, item, pan, 12, 30, 30, hold=hold)
    at = AIM_AT + 12
    steps = [[AIM_AT - 6, "move", *POINTER], pan_step(pan, AIM_AT, 1), [at, "button", 1, 1], [at + hold, "button", 1, 0], pan_step(pan, at + hold + 30, 0)]
    return {"name": name, "item": item, "start": OPEN_FIELD, "steps": steps, "updates": at + hold + 30 + END_TAIL}


def standing_trial(name, item, pan, click_after):
    """The control: stand, hold the pan input, click once."""
    steps = [[AIM_AT - 6, "move", *POINTER], pan_step(pan, AIM_AT, 1), [AIM_AT + click_after, "button", 1, 1], [AIM_AT + click_after + 4, "button", 1, 0],
             pan_step(pan, AIM_AT + click_after + 60, 0)]
    return {"name": name, "item": item, "start": OPEN_FIELD, "steps": steps, "updates": AIM_AT + click_after + 60 + END_TAIL}


def mash_trial(name, item, pan, gap):
    """Two clicks `gap` updates apart while standing, the pan input held (does a click during a swing queue a second swing?)."""
    at = AIM_AT + 20
    steps = [[AIM_AT - 6, "move", *POINTER], pan_step(pan, AIM_AT, 1), [at, "button", 1, 1], [at + 4, "button", 1, 0], [at + gap, "button", 1, 1], [at + gap + 4, "button", 1, 0],
             pan_step(pan, at + gap + 90, 0)]
    return {"name": name, "item": item, "start": OPEN_FIELD, "steps": steps, "updates": at + gap + 90 + END_TAIL}


def shove_trial(name, item, hold):
    """A shove with the shove key, standing: `hold` is `none` (no camera input), `aim` (right button held), `key` (the pan key held) or `ctrl` (the aim key held)."""
    at = AIM_AT
    # the character's facing is what the trial before left it at (the stock keeps it, ours too): every shove trial starts with the aim input held for a second at the pointer's
    # place, so that the body faces the same way whatever ran before, and then the aim input goes up
    steps = [[0, "move", *POINTER], pan_step("aim", 4, 1), pan_step("aim", 64, 0), [at - 6, "move", *POINTER]]
    if hold != "none":
        steps.append(pan_step(hold, at, 1))
    press = at + 30
    steps += [[press, "key", "space", 1], [press + 6, "key", "space", 0]]
    last = press + 6
    if hold != "none":
        steps.append(pan_step(hold, press + 90, 0))
        last = press + 90
    return {"name": name, "item": item, "start": OPEN_FIELD, "steps": steps, "updates": last + END_TAIL}


def double_swing_trials(item="Base.Plunger"):
    out = [standing_trial("A0_stand_aim_click", item, "aim", 12)]
    for d in (3, 12, 40):
        for e in (12, 40):
            for f in (0, 30):
                out.append(swing_trial(f"A1_aim_d{d}_e{e}_f{f}", item, "aim", d, e, f))
    for e in (12, 40):
        out.append(swing_trial(f"A2_aimfirst_d12_e{e}_f10", item, "aim", 12, e, 10, release_first=True))
    out.append(swing_trial("A3_ctrl_d12_e30_f30", item, "ctrl", 12, 30, 30))
    out.append(swing_trial("A4_pankey_d12_e30_f30", item, "key", 12, 30, 30))
    out.append(standing_trial("A5_pankey_stand_click", item, "key", 12))
    out.append(mash_trial("A6_mash_gap20", item, "aim", 20))
    out.append(mash_trial("A6_mash_gap40", item, "aim", 40))
    for h in (20, 60, 150):
        out.append(hold_trial(f"B1_hold{h}_stand", item, "aim", h, False))
    out.append(hold_trial("B2_hold150_run", item, "aim", 150, True))
    out.append(hold_trial("B2_hold60_run", item, "aim", 60, True))
    for before in (10, 40):
        out.append(click_before_pan_trial(f"B3_click_before_aim{before}_stop40_f30", item, "aim", before, 40, 30))
    for e in (2, 5, 15, 25):
        out.append(swing_trial(f"B4_d12_e{e}_f0", item, "aim", 12, e, 0))
    out.append(swing_trial("B4_d12_e5_f0_aimfirst", item, "aim", 12, 5, 3, release_first=True))
    out.append(swing_trial("B4_d12_e15_f0_aimfirst", item, "aim", 12, 15, 3, release_first=True))
    return out


SHOVE_ITEMS = (("hands", None), ("pan", "Base.Pan"), ("bat", "Base.BaseballBat:both"))
SHOVE_HOLDS = ("none", "aim", "key")


def shove_trials():
    return [shove_trial(f"S_{label}_{hold}", item, hold) for label, item in SHOVE_ITEMS for hold in SHOVE_HOLDS]


def swings_trial(name, item, count, every=90):
    """`count` single clicks `every` updates apart, standing with the aim input held, at nothing: the kind and the critical share of the swing (a miss each time)."""
    steps = [[AIM_AT - 6, "move", *POINTER], pan_step("aim", AIM_AT, 1)]
    for i in range(count):
        at = AIM_AT + 30 + every * i
        steps += [[at, "button", 1, 1], [at + 4, "button", 1, 0]]
    last = AIM_AT + 30 + every * count
    steps.append(pan_step("aim", last, 0))
    return {"name": name, "item": item, "start": OPEN_FIELD, "steps": steps, "updates": last + END_TAIL}


def fuzz_trial(seed, item="Base.Plunger", events=12, span=420, pan_key=False):
    """A random sequence of the owner's inputs (run on and off, the aim input on and off, a click; the pan key too when `pan_key`) with random gaps, from the seed: the search for a swing
    that no click asked for. The pan key is left out by default: on the stock the aim input died at some trial in every run and stayed dead (seeds 13, 6, 4, 4: QUESTIONS bug.stock.aimdead.001), so the stock's rows after that are void."""
    import random
    rng = random.Random(seed)
    steps = [[0, "move", *POINTER]]
    held = {"run": False, "aim": False, "key": False}
    times = sorted(rng.randrange(6, span) for _ in range(events))
    left_down_until = -1      # the right button is not pressed while the left one is down (a chord; it did not cure the stock's dead aim input, but it is not the owner's input)
    for at in times:
        action = rng.choice(["run", "run", "aim", "aim", "key", "click", "click", "click"] if pan_key else ["run", "run", "aim", "aim", "click", "click", "click", "click"])
        if action == "run":
            held["run"] = not held["run"]
            steps += [[at, "key", k, int(held["run"])] for k in RUN_KEYS]
        elif action == "aim":
            if not held["aim"] and at <= left_down_until:
                at = left_down_until + 1
            held["aim"] = not held["aim"]
            steps.append(pan_step("aim", at, int(held["aim"])))
        elif action == "key":
            held["key"] = not held["key"]
            steps.append(pan_step("key", at, int(held["key"])))
        else:
            hold = rng.choice([3, 4, 6, 10])
            steps += [[at, "button", 1, 1], [at + hold, "button", 1, 0]]
            left_down_until = at + hold
    end = span + 20
    if held["run"]:
        steps += [[end, "key", k, 0] for k in RUN_KEYS]
    if held["aim"]:
        steps.append(pan_step("aim", end, 0))
    if held["key"]:
        steps.append(pan_step("key", end, 0))
    return {"name": f"F_seed{seed:03d}", "item": item, "start": OPEN_FIELD, "steps": steps, "updates": end + 140}


def fuzz_trials(count=48):
    return [fuzz_trial(seed) for seed in range(1, count + 1)]


def cut_trial(name, item, running, aim_up_after_click, stop_after_click):
    """A swing cut short by letting the aim input go `aim_up_after_click` updates after the click, then (when `running`) the run stopped `stop_after_click` updates after the click,
    long after the swing would have ended; or, standing, nothing more happens."""
    click = AIM_AT + 12
    steps = run_steps("aim") if running else [[AIM_AT - 6, "move", *POINTER], pan_step("aim", AIM_AT, 1)]
    steps += [[click, "button", 1, 1], [click + 4, "button", 1, 0], pan_step("aim", click + aim_up_after_click, 0)]
    last = click + aim_up_after_click
    if running:
        steps += stop_steps(click + stop_after_click)
        last = max(last, click + stop_after_click)
    return {"name": name, "item": item, "start": OPEN_FIELD, "steps": steps, "updates": last + END_TAIL}


def cut_trials(item="Base.Plunger"):
    out = [cut_trial(f"G1_still_aimup{k}", item, False, k, 0) for k in (5, 20, 35)]
    out += [cut_trial(f"G2_run_aimup{k}_stop{m}", item, True, k, m) for k in (5, 20) for m in (60, 150)]
    out += [cut_trial(f"G3_run_aimup35_stop{m}", item, True, 35, m) for m in (60, 150)]
    return out


def sweep_trials(item="Base.Plunger"):
    """The click `d` updates after the aim input went down (the run-to-strafe change takes about 12 updates), the run stopped 20 updates later and the aim input let go with it."""
    return [swing_trial(f"C_d{d:02d}_e20_f0", item, "aim", d, 20, 0) for d in (0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11)]


def all_trials():
    return double_swing_trials() + shove_trials() + sweep_trials() + [swings_trial("D_swings40", "Base.Plunger", 40), swings_trial("D_swings150", "Base.Plunger", 150, every=80)] + fuzz_trials() + cut_trials()


if __name__ == "__main__":
    import json
    print(json.dumps(all_trials(), indent=None)[:2000])
    print(len(all_trials()), "trials")
