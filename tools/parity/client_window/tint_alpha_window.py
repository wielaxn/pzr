#!/usr/bin/env python3
"""Window run of the live game: the tint of a highlighted container, the pictures of the stock probe tests/oracle/ui/probes/HL_tint_nat.lua in ours (task OBJ-HIGHLIGHT-5, 2026-11-21).

    python3 tools/parity/client_window/tint_alpha_window.py --stock RUN_DIR [--targets 1,2,3] [--out DIR]

It reads the `target` rows of the stock run (the container's square and its place in the square's list, and for each stand the square beside it: `a` behind the container, `b` in front), starts
`pz-client -nosound` on a private Xvfb under the client lock with the driver tests/oracle/ui/tint_alpha_driver.lua (PZR_MENU_DRIVER), puts the character on each stand square and takes the
pictures `tn<N>_<a|b>_nat_<none|sel>_<a|b|c>.png` (the container as the game fades it, highlighted by the setters or not; ours has no setter for the object's alpha, so the held-alpha states are not
made, and the loot window is not opened, which the stock's pictures have at the top left: tools/parity/object_highlight_tint/compare.py leaves that box out). The names are the stock's.
Exit status 0: finished; 3: blocked.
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
import run_client as rc  # noqa: E402
from right_click_menus import lua_errors, take_the_lock  # noqa: E402

ROOT = rc.ROOT
DRIVER = ROOT / "tests" / "oracle" / "ui" / "tint_alpha_driver.lua"
COMMAND_FILE = "tint_alpha_cmd.txt"
LOG_FILE = "tint_alpha.log"
NOTE_WAIT_S = 25
SETTLE_S = 8.0
SHOT_GAP_S = 0.3
PARK = (1200, 690)
HOUR = 12
FACE = ""
DESATURATION = ""


def command(cache, word):
    (cache / "Lua" / COMMAND_FILE).write_text(word + "\n")


def lines_with(log_path, prefix):
    return [line for line in lg.read_log(log_path) if line.startswith(prefix)]


def ask(cache, log_path, client, word, prefix):
    before = len(lines_with(log_path, prefix))
    command(cache, word)
    deadline = time.time() + NOTE_WAIT_S
    while time.time() < deadline:
        if client.poll() is not None:
            raise RuntimeError(f"the client exited with {client.returncode} while waiting for `{word}`")
        lines = lines_with(log_path, prefix)
        if len(lines) > before:
            return lines[-1]
        time.sleep(0.2)
    raise RuntimeError(f"timed out waiting for the note of `{word}`: {lg.read_log(log_path)[-6:]}")


def stock_targets(stock):
    """The stock run's targets: [(n, where, container row, stand square)]."""
    containers, stands = {}, []
    for line in (Path(stock) / "mod_output.jsonl").read_text().splitlines():
        row = json.loads(line)
        if row.get("tag") == "target":
            d = row["d"]
            if "ctype" in d:
                containers[d["n"]] = d
            elif "where" in d:
                stands.append((d["n"], d["where"], d["stand"]))
    return [(n, where, containers[n], split(stand)) for n, where, stand in stands if n in containers]


def split(square):
    return [int(v) for v in square.split(",")] if square and square != "none" else None


class Run:
    def __init__(self, env, cache, log_path, client, out):
        self.env, self.cache, self.log_path, self.client, self.out = env, cache, log_path, client, out
        self.notes = []

    def ask(self, word, prefix):
        return ask(self.cache, self.log_path, self.client, word, prefix)

    def stand(self, square):
        self.ask(f"stand_at {square[0] + 0.5} {square[1] + 0.5}", "stood")
        self.ask(f"time_of_day {HOUR}", "time_of_day")
        if DESATURATION:
            self.ask(f"desaturation {DESATURATION}", "desaturation")
        self.ask("climate", "climate")
        if FACE:
            self.ask(f"face {FACE}", "face")
        time.sleep(SETTLE_S)

    def pictures(self, tag, kind):
        shots = self.out / "shots"
        shots.mkdir(exist_ok=True)
        rc.xdo(self.env, "mousemove", *PARK)
        time.sleep(0.4)
        for rep in ("a", "b", "c"):
            lg.screenshot(self.env, shots / f"{tag}_nat_{kind}_{rep}.png")
            time.sleep(SHOT_GAP_S)

    def both(self, n, target, where):
        """The container as the game fades it, not highlighted and highlighted, three pictures each: `tn<N>_<where>_nat_<none|sel>_<a|b|c>`."""
        tx, ty = split(target["square"])
        index = target["index"]
        tag = f"tn{n}_{where}"
        self.notes.append(self.ask(f"tint {tx} {ty} {index} 0", "tint"))
        time.sleep(0.5)
        self.notes.append({"tag": tag, "none": self.ask(f"alpha {tx} {ty} {index}", "alpha")})
        self.pictures(tag, "none")
        self.notes.append(self.ask(f"tint {tx} {ty} {index} 1", "tint"))
        time.sleep(0.5)
        self.notes.append({"tag": tag, "sel": self.ask(f"alpha {tx} {ty} {index}", "alpha")})
        self.pictures(tag, "sel")
        self.notes.append(self.ask(f"tint {tx} {ty} {index} 0", "tint"))


def run_steps(env, cache, log_path, client, out, args, result):
    rc.wait_for_window(env, client)
    lg.wait_for(log_path, "menu", 1, "the menu", client)
    time.sleep(1.0)
    command(cache, "play")
    lg.wait_for(log_path, "loading", 1, "the loading screen", client)
    lg.wait_for(log_path, "build_done", 1, "the end of the build", client)
    result["start"] = lg.click_to_end_the_loading_screen(env, client, log_path, 1)
    time.sleep(1.5)
    run = Run(env, cache, log_path, client, out)
    for n, where, target, square in stock_targets(args.stock):
        if args.targets and n not in args.targets:
            continue
        run.stand(square)
        run.stand(square)
        run.both(n, target, where)
    (out / "notes.json").write_text(json.dumps(run.notes, indent=1))
    client.send_signal(signal.SIGTERM)
    result["exit_code"] = rc.finish(client, "SIGTERM", out)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--stock", required=True, help="the stock run directory of HL_tint_nat.lua (.local/ui/ht_nat-RUN)")
    parser.add_argument("--targets", type=lambda t: [int(v) for v in t.split(",")], default=[])
    parser.add_argument("--out", default=str(rc.engine_out() / "tint_alpha_window"))
    parser.add_argument("--profile", default="release", choices=["release", "dev"])
    parser.add_argument("--build", action="store_true", help="run cargo build first (default: the binary already there)")
    parser.add_argument("--window", default="1280x720", type=lambda t: tuple(int(v) for v in t.lower().split("x")))
    parser.add_argument("--no-lock", action="store_true")
    parser.add_argument("--desaturation", default="", help="hold the climate's desaturation at this value (the stock's July noon: 0.038); default: as ours has it")
    parser.add_argument("--face", default="", help="the character faces this way at every stand (N, NE, E, SE, S, SW, W, NW); default: as the game leaves him")
    args = parser.parse_args()
    global FACE, DESATURATION
    FACE = args.face
    DESATURATION = args.desaturation
    out = Path(args.out)
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir(parents=True)
    for tool in ("Xvfb", "xdotool", "import"):
        if shutil.which(tool) is None:
            print(f"blocked: {tool} is not installed")
            return 3
    lock = None if args.no_lock else take_the_lock()
    if lock is None and not args.no_lock:
        print("blocked: the client lock stayed held")
        return 3
    scratch = Path(tempfile.mkdtemp(prefix="pzr-tint-alpha-"))
    cache = scratch / "cache"
    (cache / "Lua").mkdir(parents=True)
    display = rc.Display(scratch, screen=args.window)
    env = rc.client_env(display, scratch)
    env["PZR_MENU_DRIVER"] = str(DRIVER)
    binary = rc.build_client(args.profile) if args.build else rc.target_dir() / ("release" if args.profile == "release" else "debug") / rc.CLIENT_BINARY
    argv = [str(binary), "-nosound", f"-cachedir={cache}", "pzr", "--window", f"{args.window[0]}x{args.window[1]}", "--report", str(out / "report.json")]
    rc.require_silent_audio(env, "tint_alpha_window")
    client = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=open(out / "client.log", "w"), stderr=subprocess.STDOUT)
    log_path = cache / "Lua" / LOG_FILE
    result = {"binary": str(binary), "binary_mtime": time.ctime(Path(binary).stat().st_mtime)}
    try:
        run_steps(env, cache, log_path, client, out, args, result)
    except Exception as error:  # a harness that breaks says why
        result["error"] = str(error)
        client.kill()
        client.wait()
    finally:
        display.stop()
        shutil.copy(log_path, out / LOG_FILE) if log_path.exists() else None
        shutil.rmtree(scratch, ignore_errors=True)
    result["lua_errors"] = lua_errors(out)
    (out / "result.json").write_text(json.dumps(result, indent=1))
    print(json.dumps(result, indent=1))
    return 1 if "error" in result else 0


if __name__ == "__main__":
    sys.exit(main())
