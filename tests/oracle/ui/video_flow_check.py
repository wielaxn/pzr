#!/usr/bin/env python3
"""The screen checks of the video player (task VID1, spec/ui/video.md "Measurement plan", items 2, 3 and 4 and the preview's use of the loader).

Runs our client's menu offscreen (example `menu_input_probe`, a simulated 60 per second clock, no window, no sound) and pairs the pictures it takes with an ffmpeg
decode of the install's own files (a development reference only):

  2. geometry: the title at 1280x720, 1920x1080 and 1000x800 (the 16:9 fit, VD11) and the new game screen's preview region (67, 26, 1145x396 at 1280x720, the top
     658 rows of the 672-row file, VD15): mean absolute difference of our picture against the reference at the same size, pass at 3 of 255.
  3. pacing: the pairing fit of the preview (frames per second within 0.05 of the file's, the first draw shows frame 0), the scene cut at frame 333 of Apocalypse.bik
     within one frame, and the resume after the screen was hidden for 8 s (within 2 frames of where it stopped).
  4. fallback: the library path pointed at a missing file (`PZR_VIDEO_LIBRARY`): the title shows the still picture, `getVideo` answers nil, one log line says why.

    python3 tests/oracle/ui/video_flow_check.py [--out DIR]

Needs: crates/target/release/examples/menu_input_probe, ffmpeg, numpy, Pillow.
"""
import argparse
import json
import os
import re
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
PROBE = ROOT / "crates/target/release/examples/menu_input_probe"
SETTLE_TICKS = 60
TICK_SECONDS = 1 / 60
GEOMETRY_PASS = 3.0
RATE_PASS = 0.05
FAILED = []
OPEN_SOLO = 'local ms = MainScreen.instance; ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default")); ms.soloScreen:setVisible(true)'
PREVIEW_REGION = (67, 26, 1145, 396)
PREVIEW_VIEW = (1920, 658)
REFERENCE_SIZE = (286, 99)


def say(label, ok, detail):
    print(f"{'PASS' if ok else 'FAIL'}  {label:<46} {detail}")
    if not ok:
        FAILED.append(label)


def install_path():
    return Path(re.search(r'oracle\s*=\s*"([^"]+)"', (ROOT / ".local/config.toml").read_text()).group(1))


def run_probe(script_rows, out, size=(1280, 720), extra_env=None):
    out.mkdir(parents=True, exist_ok=True)
    script = out / "script.jsonl"
    script.write_text("\n".join(json.dumps(row) for row in script_rows) + "\n")
    env = dict(os.environ, PZR_AUDIO="nosound")
    env.update(extra_env or {})
    done = subprocess.run([str(PROBE), "--script", str(script), "--engine-background", "on", "--out", str(out), "--cache", str(out / "cache"), "--size", f"{size[0]}x{size[1]}"],
                          capture_output=True, text=True, env=env, cwd=ROOT / "crates")
    if done.returncode != 0:
        print(done.stdout, done.stderr)
        raise SystemExit("the probe failed")
    return done


def reference_frames(video, filter_chain, size):
    command = ["ffmpeg", "-v", "error", "-i", str(video), "-vf", filter_chain, "-f", "rawvideo", "-pix_fmt", "rgb24", "-"]
    data = subprocess.run(command, capture_output=True, check=True).stdout
    return np.frombuffer(data, dtype=np.uint8).reshape(-1, size[1], size[0], 3).astype(int)


def shrink(picture, region, size):
    x, y, width, height = region
    return np.asarray(picture.convert("RGB").crop((x, y, x + width, y + height)).resize(size, Image.BOX)).astype(int)


def best_frame(shot, frames):
    differences = np.abs(frames - shot).mean(axis=(1, 2, 3))
    return int(differences.argmin()), float(differences.min())


def fit_line(ticks, frames):
    slope, offset = np.polyfit(np.asarray(ticks) * TICK_SECONDS, np.asarray(frames, dtype=float), 1)
    return slope, offset


def title_geometry(out, videos):
    video = videos / "title_screen_background.bik"
    for size in ((1280, 720), (1920, 1080), (1000, 800)):
        folder = out / f"title_{size[0]}x{size[1]}"
        run_probe([{"frame": 4, "do": "shot", "name": "a"}], folder, size)
        scale = min(size[0] / 16, size[1] / 9)
        width, height = int(scale * 16), int(scale * 9)
        x, y = (size[0] - width) // 2, (size[1] - height) // 2
        shot = Image.open(folder / "a.png")
        small = (width // 4, height // 4)
        # the menu's buttons sit at the left: compare the right 60 % of the picture and leave the bottom bar
        right = (x + int(width * 0.4), y, int(width * 0.6), int(height * 0.9))
        ours = shrink(shot, right, (int(width * 0.6) // 4, int(height * 0.9) // 4))
        tick = SETTLE_TICKS + 4 + 1
        expected = tick - 1
        references = reference_frames(video, f"select=between(n\\,{expected - 2}\\,{expected + 2}),scale={small[0]}:{small[1]}:flags=area", small)
        wanted = np.stack([r[: int(height * 0.9) // 4, int(small[0] * 0.4): int(small[0] * 0.4) + int(width * 0.6) // 4] for r in references])
        ours = ours[: wanted.shape[1], : wanted.shape[2]]
        index, difference = best_frame(ours, wanted[:, : ours.shape[0], : ours.shape[1]])
        outside = np.asarray(shot.convert("RGB")).astype(int)
        black_ok = True
        if size == (1000, 800):
            clear_columns = slice(size[0] * 45 // 100, size[0] * 8 // 10)
            black_ok = outside[:y - 1, clear_columns].max() == 0 and outside[y + height + 1:size[1] - 60, clear_columns].max() == 0
        say(f"geometry: title at {size[0]}x{size[1]}", difference <= GEOMETRY_PASS and black_ok,
            f"rectangle {width}x{height} at ({x}, {y}); mean difference {difference:.2f} of 255 against frame {expected - 2 + index} (expected {expected}); black outside {black_ok}")


def preview_script():
    rows = [{"frame": 0, "do": "lua", "chunk": OPEN_SOLO}]
    rows += [{"frame": f, "do": "shot", "name": f"s{f:04d}"} for f in range(3, 600, 40)]
    rows += [{"frame": f, "do": "shot", "name": f"s{f:04d}"} for f in range(640, 700)]
    rows += [{"frame": 700, "do": "lua", "chunk": "MainScreen.instance.soloScreen:setVisible(false)"}]
    rows += [{"frame": 1180, "do": "lua", "chunk": "MainScreen.instance.soloScreen:setVisible(true)"}]
    rows += [{"frame": f, "do": "shot", "name": f"s{f:04d}"} for f in (1181, 1183, 1190)]
    return rows


def preview_checks(out, videos):
    folder = out / "preview"
    rows = preview_script()
    run_probe(rows, folder)
    references = reference_frames(videos / "Apocalypse.bik", f"crop={PREVIEW_VIEW[0]}:{PREVIEW_VIEW[1]}:0:0,scale={REFERENCE_SIZE[0]}:{REFERENCE_SIZE[1]}:flags=area", REFERENCE_SIZE)
    paired = {}
    for row in rows:
        if row["do"] != "shot":
            continue
        shot = shrink(Image.open(folder / f"{row['name']}.png"), PREVIEW_REGION, REFERENCE_SIZE)
        paired[row["frame"]] = best_frame(shot, references)
    worst_difference = max(difference for _, difference in paired.values())
    say("geometry: preview region (67, 26, 1145x396)", worst_difference <= GEOMETRY_PASS, f"worst mean difference {worst_difference:.2f} of 255 over {len(paired)} pictures against the top 658 rows of the decode")
    before_hide = {frame: value[0] for frame, value in paired.items() if frame <= 699}
    ticks, frames = list(before_hide), list(before_hide.values())
    rate, offset = fit_line([SETTLE_TICKS + t + 1 for t in ticks], frames)
    say("pacing: rate", abs(rate - 30000 / 1001) <= RATE_PASS, f"fit {rate:.3f} frames per second against 29.970, {len(ticks)} pairings, frame {offset:.2f} at tick 0")
    cut_ticks = [t for t in range(640, 700) if t in paired]
    cut_first = next(t for t in cut_ticks if paired[t][0] >= 333)
    first_draw_tick = int(round(-offset / rate / TICK_SECONDS)) if rate else 0
    predicted = (333 / (30000 / 1001)) / TICK_SECONDS + first_draw_tick
    say("pacing: scene cut at frame 333", abs((SETTLE_TICKS + cut_first + 1) - predicted) <= 2.1,
        f"first picture of the new scene at tick {SETTLE_TICKS + cut_first + 1}, the file's rate puts frame 333 at tick {predicted:.1f} (one frame is 2.0 ticks)")
    stopped = paired[699][0]
    resumed = [paired[f][0] for f in (1181, 1183, 1190)]
    say("pacing: resume after 8 s hidden", resumed[0] - stopped <= 2 and resumed[0] >= stopped,
        f"stopped at frame {stopped}, first picture after showing again {resumed[0]}, then {resumed[1:]}")
    opened_tick = SETTLE_TICKS + 1 + 1
    first_draw_tick = -offset / rate / TICK_SECONDS
    say("pacing: first draw", abs(first_draw_tick - opened_tick) <= 1.5 and paired[3][0] <= 2,
        f"the fit puts the first draw at tick {first_draw_tick:.1f} (the screen was opened in tick {opened_tick - 1}); the picture 3 ticks after opening shows frame {paired[3][0]} (expected 1)")


def fallback_checks(out, videos):
    folder = out / "fallback"
    missing = str(out / "no-such-library.so")
    rows = [{"frame": 0, "do": "lua", "chunk": OPEN_SOLO}, {"frame": 20, "do": "shot", "name": "preview"},
            {"frame": 21, "do": "eval", "name": "getvideo", "chunk": 'return tostring(getVideo("Apocalypse.bik", 1920, 658))'}]
    run_probe(rows, folder, extra_env={"PZR_VIDEO_LIBRARY": missing})
    evals = [json.loads(line) for line in (folder / "evals.jsonl").read_text().splitlines()]
    answer = next(row["text"] for row in evals if row["name"] == "getvideo")
    say("fallback: getVideo without the library", answer == "nil", f"answer {answer}")
    log = (folder / "client.log").read_text() if (folder / "client.log").exists() else ""
    lines = [line for line in log.splitlines() if "video is off" in line]
    say("fallback: one log line", len(lines) == 1, f"{len(lines)} line(s): {lines[:1]}")
    still = out / "fallback_title"
    run_probe([{"frame": 4, "do": "shot", "name": "a"}], still, extra_env={"PZR_VIDEO_LIBRARY": missing})
    run_probe([{"frame": 4, "do": "shot", "name": "a"}], out / "video_title")
    different = float(np.abs(np.asarray(Image.open(still / "a.png").convert("RGB")).astype(int) - np.asarray(Image.open(out / "video_title" / "a.png").convert("RGB")).astype(int)).mean())
    say("fallback: title shows the still picture", different > 0.5, f"mean difference to the video's picture {different:.2f} (the still twin is a different picture)")


def libraries_mapped_during(command, folder):
    """The names of the libraries of `names` that were mapped into the probe at any sample while it ran."""
    process = subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=dict(os.environ, PZR_AUDIO="nosound"), cwd=ROOT / "crates")
    seen, polls = set(), 0
    while process.poll() is None:
        try:
            maps = Path(f"/proc/{process.pid}/maps").read_text()
        except OSError:
            break
        seen |= {name for name in ("libBink2x64", "libopenal", "libpulse", "libasound", "libpipewire", "libfmod") if name in maps}
        polls += 1
    return seen, polls


def option_off_check(out):
    folder = out / "option_off"
    folder.mkdir(parents=True, exist_ok=True)
    rows = [{"frame": 0, "do": "lua", "chunk": OPEN_SOLO}, {"frame": 300, "do": "shot", "name": "end"},
            {"frame": 301, "do": "eval", "name": "getvideo", "chunk": 'return tostring(getVideo("Apocalypse.bik", 1920, 658))'}]
    script = folder / "script.jsonl"
    script.write_text("\n".join(json.dumps(row) for row in rows) + "\n")
    command = [str(PROBE), "--script", str(script), "--engine-background", "on", "--out", str(folder), "--cache", str(folder / "cache"), "--option", "doVideoEffects=false"]
    seen, polls = libraries_mapped_during(command, folder)
    answer = json.loads((folder / "evals.jsonl").read_text().splitlines()[-1])["text"]
    say("option off: no library call, getVideo nil", "libBink2x64" not in seen and answer == "nil", f"{polls} samples: libraries {sorted(seen)}; getVideo answered {answer}")


def silence_checks(out):
    folder = out / "silence"
    folder.mkdir(parents=True, exist_ok=True)
    rows = [{"frame": 0, "do": "lua", "chunk": OPEN_SOLO}] + [{"frame": 400, "do": "shot", "name": "end"}]
    script = folder / "script.jsonl"
    script.write_text("\n".join(json.dumps(row) for row in rows) + "\n")
    streams = lambda: set(subprocess.run(["pactl", "list", "sink-inputs", "short"], capture_output=True, text=True).stdout.splitlines())
    before = streams()
    command = [str(PROBE), "--script", str(script), "--engine-background", "on", "--out", str(folder), "--cache", str(folder / "cache")]
    process = subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=dict(os.environ, PZR_AUDIO="nosound"), cwd=ROOT / "crates")
    seen_libraries, new_streams, polls = set(), set(), 0
    while process.poll() is None:
        try:
            maps = Path(f"/proc/{process.pid}/maps").read_text()
        except OSError:
            break
        seen_libraries |= {name for name in ("libBink2x64", "libopenal", "libpulse", "libasound", "libpipewire", "libfmod") if name in maps}
        new_streams |= streams() - before
        polls += 1
    say("silence: no audio library mapped, no new stream", seen_libraries == {"libBink2x64"} and not new_streams, f"{polls} samples of the running client (title video and preview playing): libraries {sorted(seen_libraries)} (the Bink runtime itself is the one expected), new sink inputs {sorted(new_streams)}")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", default=str(ROOT / ".local/video-bb/flow"))
    arguments = parser.parse_args()
    out = Path(arguments.out)
    videos = install_path() / "media/videos"
    title_geometry(out, videos)
    preview_checks(out, videos)
    fallback_checks(out, videos)
    silence_checks(out)
    option_off_check(out)
    print("FAILED: " + ", ".join(FAILED) if FAILED else "ALL PASS")
    return 1 if FAILED else 0


if __name__ == "__main__":
    sys.exit(main())
