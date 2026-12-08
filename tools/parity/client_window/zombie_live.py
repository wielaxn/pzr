#!/usr/bin/env python3
"""Window run of the zombie testbed in the live game (task ZOMBIE-TESTBED-LIVE): the game behind the menu's Play started with `-debug` and the sandbox option `Zombies` at none, a zombie placed near the
player by the tester's command file, hit by a debug call, and the pictures of the real window at zoom 1, 0.75 and 0.5.

    python3 tools/parity/client_window/zombie_live.py [--out DIR] [--profile release|dev] [--adapter-name TEXT] [--software] [--levels 100,75,50] [--no-debug]

It starts `pz-client -nosound -debug` (the stock's start, the menu) on a private Xvfb (nothing appears on any desktop; PZR_AUDIO is silent) under the client lock,
with a scratch cache folder, the driver tests/oracle/ui/pick_zoom_driver.lua (PZR_MENU_DRIVER: the creation screens, `zoom_state`) and the zombie command file
named by PZR_GAME_ZOMBIE_FILE (the commands are in crates/apps/client/src/play/zombie_commands.rs: `place DX DY ...`, `hit WHICH [damage=D] [down]`, `clear`). At each zoom level it takes
the window's pictures of the empty scene, the idle zombie, the zombie a moment after a hit (staggering) and the zombie after a killing hit (lying), and then clears
the zombies and takes the empty scene again. The pictures are the window's own (screenshots of the private display), kept for a look.

Checks (each PASS or FAIL, written to result.json), per level:
  idle      the picture differs from the empty scene in at least MIN_BODY_PIXELS pixels round the zombie's place: it is drawn;
  stagger   the picture after the hit differs from the idle one round the zombie (the stagger pose and the push);
  lying     the picture after the killing hit differs from the idle one round the zombie;
  cleared   after `clear` the picture is the empty scene again outside the player's box (at most MAX_NOISE_PIXELS pixels differ).
`--walk` takes no stagger pictures: it places an active zombie three squares west of the player (`place -3 0 active speed=fast`, ZOMBIE-MOVE) and takes a picture every WALK_GAP_S
seconds for WALK_SHOTS pictures; the checks are `walk_seen` (the zombie is drawn) and `walk_closes_in` (the middle of what changed against the empty scene, outside the player's box,
moves toward the player by at least MIN_WALK_PIXELS pixels). `--attack` places an active zombie that attacks (`place -3 0 active speed=fast`, ZOMBIE-ATTACK: no `noattack`) and takes a picture every ATTACK_GAP_S seconds for ATTACK_SHOTS pictures, 25 s of the zombie
walking up, attacking and attacking again; the checks are `attack_seen` (the zombie is drawn) and `attack_moves` (in contact, the pictures differ round the zombie by at least MIN_POSE_PIXELS pixels from one
picture to the next in at least ATTACK_POSE_PAIRS pairs: the attack and the bite are played, where a zombie that does not attack stands still). `--cost none|one` takes no pictures: it walks the player back and forth for COST_SECONDS at zoom 1 with no zombie or with one placed beside the player, and prints the
mean time of the client's compose step (the report's `draw_seconds` over `pictures_composed`), the one number of what a zombie costs a frame.
`--layers` places zombies dressed from a pinned list (`worn=`, D1560; BUG-CLOTHING-OVERLAP-FIX) and takes one picture of each at zoom 100 (`layers_<case>.png`): a jumper and a hoodie under a
jacket, the jacket and the jumper alone, the tints of the stock's pinned-state picture; a look at whether the covered garment shows inside the outer one.
`--no-debug` starts the game without `-debug`: it only checks that the same command file changes nothing (the picture equals the empty one).
Exit status 0: every check passed; 1: a check failed; 3: blocked.
"""
import argparse
import json
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import live_game as lg  # noqa: E402
import pick_zoom_window as pz  # noqa: E402
import run_client as rc  # noqa: E402
from right_click_menus import lua_errors, take_the_lock  # noqa: E402

ROOT = rc.ROOT
DRIVER = ROOT / "tests" / "oracle" / "ui" / "pick_zoom_driver.lua"
DEFAULT_LEVELS = [100, 75, 50]
PLACE_AT = (-1.0, 1.0)         # squares east and south of the player: the floor left of the player on the screen, in the same room
CHANGE_LEVEL = 20              # grey levels two pixels must differ by to count
MIN_BODY_PIXELS = 600
MIN_POSE_PIXELS = 150
MAX_NOISE_PIXELS = 400
WALK_PLACE = (-3.0, 0.0)       # squares east and south of the player: three squares west, in the same room
WALK_SHOTS = 8
WALK_GAP_S = 0.3
MIN_WALK_PIXELS = 30
BOX_HALF_WIDTH = 150           # pixels round the zombie's place that its picture lies in, at zoom 1 (scaled by the zoom)
BOX_ABOVE = 230
BOX_BELOW = 60
SETTLE_S = 1.2
STAGGER_AFTER_S = 0.25         # the stagger lasts 0.68 s: the picture is taken a quarter second after the hit
LYING_AFTER_S = 3.2            # the fall lasts 1.17 s
WINDOW = (1280, 720)
COST_SECONDS = 12
ATTACK_SHOTS = 28
ATTACK_GAP_S = 0.25
ATTACK_POSE_PAIRS = 4
CONTACT_BOX = (-150, -200, -10, 50)   # pixels from the middle of the window: the zombie in contact stands left of the played body
CHARACTER_WINDOW_CLOSE = (308, 108)   # the close button of the character window at the start of a game


def zombie_command(path, text):
    Path(path).write_text(text + "\n")


def zombie_box(zoom, player):
    """The box of the window the zombie placed at PLACE_AT stands in, from the camera's own follow (the projection of the player's place)."""
    spot = pz.screen_point(player, zoom, (player[0] + PLACE_AT[0], player[1] + PLACE_AT[1], player[2]))
    left = round(spot[0] - BOX_HALF_WIDTH / zoom)
    top = round(spot[1] - BOX_ABOVE / zoom)
    return (max(left, 0), max(top, 0), min(round(spot[0] + BOX_HALF_WIDTH / zoom), WINDOW[0]), min(round(spot[1] + BOX_BELOW / zoom), WINDOW[1]))


def changed_pixels(first, second, box=None, outside=None):
    """Pixels that differ by more than CHANGE_LEVEL grey levels, inside `box` (or everywhere), not counting the pixels inside `outside`."""
    from PIL import Image, ImageChops, ImageDraw
    difference = ImageChops.difference(Image.open(first).convert("L"), Image.open(second).convert("L")).point(lambda v: 255 if v > CHANGE_LEVEL else 0)
    if outside:
        ImageDraw.Draw(difference).rectangle(outside, fill=0)
    if box:
        difference = difference.crop(box)
    return difference.histogram()[255]


def player_box(zoom):
    """The box round the played body at the middle of the window."""
    return (WINDOW[0] // 2 - round(100 / zoom), WINDOW[1] // 2 - round(230 / zoom), WINDOW[0] // 2 + round(100 / zoom), WINDOW[1] // 2 + round(100 / zoom))


def shoot(env, out, name):
    path = out / f"{name}.png"
    lg.screenshot(env, path)
    return path


def one_level(env, cache, log_path, client, out, level, zombie_file, result, debug):
    zoom, player = pz.go_to_level(env, cache, log_path, client, level)
    time.sleep(SETTLE_S)
    box = zombie_box(zoom, player)
    avoid = player_box(zoom)
    note = result["levels"][str(level)] = {"zoom": zoom, "player": list(player), "box": list(box)}
    checks = result["checks"]
    empty = shoot(env, out, f"z{level}_empty")
    zombie_command(zombie_file, f"place {PLACE_AT[0]} {PLACE_AT[1]} health=3")
    time.sleep(SETTLE_S)
    idle = shoot(env, out, f"z{level}_idle")
    note["idle_pixels"] = changed_pixels(empty, idle, box)
    if not debug:
        checks[f"nothing_{level}"] = changed_pixels(empty, idle, None, avoid) <= MAX_NOISE_PIXELS
        return
    checks[f"idle_{level}"] = note["idle_pixels"] >= MIN_BODY_PIXELS
    zombie_command(zombie_file, "hit 0 damage=1")
    time.sleep(STAGGER_AFTER_S)
    stagger = shoot(env, out, f"z{level}_stagger")
    note["stagger_pixels"] = changed_pixels(idle, stagger, box)
    checks[f"stagger_{level}"] = note["stagger_pixels"] >= MIN_POSE_PIXELS
    time.sleep(2.0)
    zombie_command(zombie_file, "hit 0 damage=100")
    time.sleep(LYING_AFTER_S)
    lying = shoot(env, out, f"z{level}_lying")
    note["lying_pixels"] = changed_pixels(idle, lying, box)
    checks[f"lying_{level}"] = note["lying_pixels"] >= MIN_POSE_PIXELS
    zombie_command(zombie_file, "clear")
    time.sleep(SETTLE_S)
    cleared = shoot(env, out, f"z{level}_cleared")
    note["cleared_pixels_outside_player"] = changed_pixels(empty, cleared, None, avoid)
    checks[f"cleared_{level}"] = note["cleared_pixels_outside_player"] <= MAX_NOISE_PIXELS


LAYER_CASES = {
    "jumper_jacket": "Base.Jumper_VNeck#0.9:0.25:0.25,Base.Jacket_WhiteTINT#0.25:0.35:0.7",
    "jacket": "Base.Jacket_WhiteTINT#0.25:0.35:0.7",
    "hoodie_jacket": "Base.HoodieDOWN_WhiteTINT#0.9:0.25:0.25,Base.Jacket_WhiteTINT#0.25:0.35:0.7",
    "jumper": "Base.Jumper_VNeck#0.9:0.25:0.25",
}


def layers_run(env, cache, log_path, client, out, zombie_file, result):
    """One zombie at a time, dressed from a pinned list and facing the player: its picture, then `clear`."""
    pz.go_to_level(env, cache, log_path, client, 100)
    time.sleep(SETTLE_S)
    for name, worn in LAYER_CASES.items():
        zombie_command(zombie_file, f"place {PLACE_AT[0]} {PLACE_AT[1]} health=3 worn={worn}")
        time.sleep(SETTLE_S + 1.0)
        shoot(env, out, f"layers_{name}")
        zombie_command(zombie_file, "clear")
        time.sleep(SETTLE_S)
    result["checks"]["layers_taken"] = all((out / f"layers_{name}.png").exists() for name in LAYER_CASES)


def changed_middle(first, second, outside):
    """The middle (x, y) of the pixels that differ by more than CHANGE_LEVEL grey levels, not counting the pixels inside `outside`; None when too few differ."""
    from PIL import Image, ImageChops, ImageDraw
    difference = ImageChops.difference(Image.open(first).convert("L"), Image.open(second).convert("L")).point(lambda v: 255 if v > CHANGE_LEVEL else 0)
    ImageDraw.Draw(difference).rectangle(outside, fill=0)
    if difference.histogram()[255] < MIN_BODY_PIXELS:
        return None
    left, top, right, bottom = difference.getbbox()
    return ((left + right) / 2, (top + bottom) / 2)


def walk_run(env, cache, log_path, client, out, zombie_file, result):
    """An active zombie placed beside the player walks to it: a series of pictures, and the middle of the zombie's pixels moves toward the player."""
    zoom, player = pz.go_to_level(env, cache, log_path, client, 100)
    time.sleep(SETTLE_S)
    avoid = player_box(zoom)
    empty = shoot(env, out, "walk_empty")
    zombie_command(zombie_file, f"place {WALK_PLACE[0]} {WALK_PLACE[1]} health=3 active speed=fast")
    middles = []
    for index in range(WALK_SHOTS):
        time.sleep(WALK_GAP_S)
        middles.append(changed_middle(empty, shoot(env, out, f"walk_{index}"), avoid))
    result["walk_middles"] = middles
    seen = [middle for middle in middles if middle]
    result["checks"]["walk_seen"] = bool(seen)
    result["checks"]["walk_closes_in"] = len(seen) >= 2 and seen[-1][0] - seen[0][0] >= MIN_WALK_PIXELS


def attack_run(env, cache, log_path, client, out, zombie_file, result):
    """An active zombie that attacks is placed three squares west of the player: pictures while it walks up, attacks and bites, and the pictures differ in contact."""
    zoom, player = pz.go_to_level(env, cache, log_path, client, 100)
    time.sleep(SETTLE_S)
    avoid = player_box(zoom)
    centre = (WINDOW[0] // 2, WINDOW[1] // 2)
    box = (centre[0] + CONTACT_BOX[0], centre[1] + CONTACT_BOX[1], centre[0] + CONTACT_BOX[2], centre[1] + CONTACT_BOX[3])
    empty = shoot(env, out, "attack_empty")
    quiet = shoot(env, out, "attack_empty_2")
    result["quiet_pixels"] = changed_pixels(empty, quiet, box)
    zombie_command(zombie_file, f"place {WALK_PLACE[0]} {WALK_PLACE[1]} health=3 active speed=fast")
    shots = []
    for index in range(ATTACK_SHOTS):
        time.sleep(ATTACK_GAP_S)
        shots.append(shoot(env, out, f"attack_{index:02d}"))
    result["attack_changed_vs_empty"] = [changed_pixels(empty, shot, None, avoid) for shot in shots]
    pairs = [changed_pixels(first, second, box) for first, second in zip(shots[10:], shots[11:])]
    result["attack_pair_pixels"] = pairs
    result["checks"]["attack_seen"] = max(result["attack_changed_vs_empty"]) >= MIN_BODY_PIXELS
    result["checks"]["attack_moves"] = sum(1 for pixels in pairs if pixels >= MIN_POSE_PIXELS) >= ATTACK_POSE_PAIRS


def compose_stats(report_path):
    """The time the client put its pictures together in, over the whole game: pictures, seconds and the mean in milliseconds (the report's `draw_seconds` and `pictures_composed`)."""
    report = json.loads(Path(report_path).read_text())
    pictures, seconds = report.get("pictures_composed", 0), report.get("draw_seconds", 0.0)
    return {"pictures": pictures, "seconds": round(seconds, 3), "mean_ms": round(1000 * seconds / pictures, 3) if pictures else None}


def walk_back_and_forth(env, seconds):
    """Holds `d` and `a` in turn, half a second each, for `seconds`: the camera follows the player, so every frame is composed anew."""
    end = time.time() + seconds
    keys = ["d", "a"]
    while time.time() < end:
        key = keys[0]
        keys.reverse()
        rc.xdo(env, "keydown", key)
        time.sleep(0.5)
        rc.xdo(env, "keyup", key)


def run_cost(env, zombie_file, out, args, result):
    if args.cost == "one":
        zombie_command(zombie_file, f"place {PLACE_AT[0]} {PLACE_AT[1]} health=3")
        time.sleep(SETTLE_S)
    walk_back_and_forth(env, COST_SECONDS)


def run_steps(env, cache, log_path, client, out, args, zombie_file, result):
    rc.wait_for_window(env, client)
    lg.wait_for(log_path, "menu", 1, "the menu", client)
    time.sleep(1.0)
    pz.command(cache, "play")
    lg.wait_for(log_path, "loading", 1, "the loading screen", client)
    lg.wait_for(log_path, "build_done", 1, "the end of the build", client)
    result["start"] = lg.click_to_end_the_loading_screen(env, client, log_path, 1)
    time.sleep(1.5)
    result["world_changed_pixels"] = lg.require_world_running(env, out)
    # the character window the game opens at its start covers the middle of the screen: its close button is shut with a real click
    pz.click(env, CHARACTER_WINDOW_CLOSE, 1)
    time.sleep(SETTLE_S)
    result["levels"] = {}
    if args.layers:
        layers_run(env, cache, log_path, client, out, zombie_file, result)
        levels = []
    elif args.attack:
        attack_run(env, cache, log_path, client, out, zombie_file, result)
        levels = []
    elif args.walk:
        walk_run(env, cache, log_path, client, out, zombie_file, result)
        levels = []
    elif args.cost:
        run_cost(env, zombie_file, out, args, result)
        levels = []
    else:
        levels = args.levels
    for level in levels:
        one_level(env, cache, log_path, client, out, level, zombie_file, result, not args.no_debug)
    client.send_signal(signal.SIGTERM)
    result["exit_code"] = rc.finish(client, "SIGTERM", out)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", default=str(rc.engine_out() / "zombie_live"))
    parser.add_argument("--profile", default="release", choices=["release", "dev"])
    parser.add_argument("--adapter-name", default="")
    parser.add_argument("--software", action="store_true")
    parser.add_argument("--levels", type=lambda text: [int(v) for v in text.split(",")], default=DEFAULT_LEVELS, help="zoom levels in percent")
    parser.add_argument("--cost", choices=["none", "one"], help="measure the compose step with no zombie or one, instead of taking pictures")
    parser.add_argument("--walk", action="store_true", help="place an active zombie and take pictures of it walking to the player, instead of the stagger and lying pictures")
    parser.add_argument("--attack", action="store_true", help="place an active zombie that attacks and take pictures of it walking up, attacking and biting")
    parser.add_argument("--layers", action="store_true", help="place zombies dressed from pinned lists (worn=) and take their pictures")
    parser.add_argument("--no-debug", action="store_true", help="start without -debug: the command file must change nothing")
    parser.add_argument("--no-lock", action="store_true")
    args = parser.parse_args()
    out = Path(args.out)
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir(parents=True)
    for tool in ("Xvfb", "xdotool"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
    lock = None if args.no_lock else take_the_lock()
    if lock is None and not args.no_lock:
        print("blocked: the client lock stayed held")
        return 3
    scratch = Path(tempfile.mkdtemp(prefix="pzr-zombie-live-"))
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    zombie_file = scratch / "zombie_commands.txt"
    display = rc.Display(scratch)
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(DRIVER)
    env["PZR_GAME_ZOMBIE_FILE"] = str(zombie_file)
    env["PZR_SET"] = "\n".join([env.get("PZR_SET", ""), "option.zoomLevels2x=" + ";".join(str(level) for level in sorted(set(args.levels + [100])))]).strip("\n")
    argv = [str(rc.build_client(args.profile)), "-nosound"]
    if not args.no_debug:
        argv += ["-debug"]
    argv += [f"-cachedir={cache}", "pzr", "--report", str(out / "report.json")]
    if args.adapter_name:
        argv += ["--adapter-name", args.adapter_name]
    if args.software:
        argv += ["--software"]
    rc.require_silent_audio(env, "zombie_live")
    client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(out / "client.log", "w"), stderr=subprocess.STDOUT)
    pz.CLIENT_LOG = out / "client.log"
    log_path = cache / "Lua" / "pick_zoom.log"
    result = {"checks": {}}
    try:
        run_steps(env, cache, log_path, client, out, args, zombie_file, result)
    except Exception as error:  # a harness that breaks says why
        result["error"] = str(error)
        client.kill()
        client.wait()
    finally:
        display.stop()
        shutil.copy(log_path, out / "pick_zoom.log") if log_path.exists() else None
        shutil.rmtree(scratch, ignore_errors=True)
    if args.cost and (out / "report.json").exists():
        result["compose"] = compose_stats(out / "report.json")
    status = 1 if "error" in result else 0
    for name, ok in result["checks"].items():
        print(f"{'PASS' if ok else 'FAIL'}  {name}")
        status |= not ok
    (out / "result.json").write_text(json.dumps(result, indent=1))
    print(json.dumps({key: value for key, value in result.items() if key != "checks"}, indent=1))
    return int(bool(status))


if __name__ == "__main__":
    sys.exit(main())
