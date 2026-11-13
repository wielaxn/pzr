#!/usr/bin/env python3
"""Does the stock client play the audio of its Bink videos, and through what? (task U6, observation tool; stock only, nothing reaches a sound device.)

The client's FMOD output is silent by construction and its video audio goes through OpenAL (the video library asks for an OpenAL sound system), so this run
sends OpenAL's output to a WAVE FILE instead of the null backend: OpenAL Soft's `wave` backend writes the mixed stream to a file and opens no device. The
runner stays the usual one (tools/oracle/ui_oracle.py: scratch profile, hidden gamescope, private audio runtime directory, client lock); only the OpenAL
settings of its silent audio environment are replaced. While the scenario runs, a watcher records which `.bik` files the client has open (from /proc) and
the size of the WAVE file over time; the report says which video files were open when and whether any non-silent sample was written.

    python3 tools/oracle/resource_guard.py run --role ui -- python3 tests/oracle/audio/video_audio_probe.py [--scenario FILE] [--label NAME]

Result: .local/video-audio/<label>-<run id>/{report.json, openal.wav, alsoft.log} plus the usual .local/ui/<label>-<run id>/. Python 3.11+, standard library only.
"""
import argparse
import array
import importlib.util
import json
import os
import sys
import threading
import time
import wave
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
OUT_ROOT = ROOT / ".local" / "video-audio"
POLL_S = 0.5
SHIM_SOURCE = ROOT / "tests" / "oracle" / "audio" / "openal_shim" / "openal_trace.c"
SHIM_DIR = ROOT / ".local" / "audio" / "openal_shim"


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


class Watcher(threading.Thread):
    """Samples the video files open in any process and the size of the WAVE file."""

    def __init__(self, wav):
        super().__init__(daemon=True)
        self.wav, self.stop_flag = wav, threading.Event()
        self.opened, self.sizes = {}, []

    def run(self):
        while not self.stop_flag.is_set():
            now = time.time()
            for proc in Path("/proc").iterdir():
                if not proc.name.isdigit():
                    continue
                try:
                    for fd in (proc / "fd").iterdir():
                        target = os.readlink(fd)
                        if "/media/videos/" in target and target.endswith((".bik", ".bk2")):
                            self.opened.setdefault(Path(target).name, now)
                except OSError:
                    continue
            if self.wav.exists():
                self.sizes.append((now, self.wav.stat().st_size))
            time.sleep(POLL_S)


def summarise_calls(path):
    """Call counts by function and the first and last time of the playing calls (milliseconds since the stand-in loaded)."""
    if not path.exists():
        return {"error": "no log: the library path did not reach the video library or it never opened OpenAL"}
    counts, first, last, queued, peak = {}, {}, {}, 0, 0
    for line in path.read_text(errors="replace").splitlines():
        parts = line.split()
        if len(parts) < 3:
            continue
        ms, name = int(parts[0]), parts[1]
        counts[name] = counts.get(name, 0) + 1
        first.setdefault(name, ms)
        last[name] = ms
        if name == "alBufferData":
            queued += int(parts[5])
        if name == "alBufferData.peak16":
            peak = max(peak, int(parts[2]))
    return {"counts": counts, "first_ms": first, "last_ms": last, "buffer_data_bytes": queued, "largest_sample_16bit": peak}


def analyse(wav_path):
    """Per-second RMS of the WAVE file (OpenAL Soft writes 32-bit float or 16-bit samples) and the format."""
    import struct
    if not wav_path.exists():
        return {"error": "no WAVE file"}
    raw = wav_path.read_bytes()
    pos, fmt, data = 12, None, b""
    while pos < len(raw) - 8:
        chunk, size = raw[pos:pos + 4], struct.unpack("<I", raw[pos + 4:pos + 8])[0]
        if chunk == b"fmt ":
            fmt = struct.unpack("<HHIIHH", raw[pos + 8:pos + 24])
        if chunk == b"data":
            data = raw[pos + 8:] if size > len(raw) else raw[pos + 8:pos + 8 + size]
            break
        pos += 8 + size + (size & 1)
    tag, channels, rate, _, _, bits = fmt
    samples = array.array("f" if bits == 32 else "h")
    samples.frombytes(data[: len(data) // (bits // 8) * (bits // 8)])
    step = rate * channels
    per_second = [round((sum(x * x for x in samples[i:i + step]) / max(len(samples[i:i + step]), 1)) ** 0.5, 4) for i in range(0, len(samples), step)]
    return {"rate": rate, "channels": channels, "bits": bits, "seconds": len(per_second), "rms_per_second": per_second,
            "non_silent_seconds": sum(1 for v in per_second if v > 0)}


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--scenario", default=str(ROOT / "tests" / "oracle" / "audio" / "scenarios" / "video_audio.lua"))
    ap.add_argument("--label", default="video-audio")
    ap.add_argument("--seconds", type=int, default=120)
    args = ap.parse_args()
    run_id = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + os.urandom(3).hex()
    out = OUT_ROOT / f"{args.label}-{run_id}"
    out.mkdir(parents=True, exist_ok=True)
    wav = out / "openal.wav"
    uio = load("pzr_ui_oracle_module", ROOT / "tools" / "oracle" / "ui_oracle.py")
    cap = uio.scr.cap
    original = cap.silent_audio_env

    def with_wave_output(private_dir):
        env = original(private_dir)
        conf = out / "alsoft.conf"
        conf.write_text(f"[general]\ndrivers=wave\n[wave]\nfile={wav}\n")
        env.update({"ALSOFT_DRIVERS": "wave", "ALSOFT_CONF": str(conf), "ALSOFT_LOGLEVEL": "3", "ALSOFT_LOGFILE": str(out / "alsoft.log")})
        return env

    def build_shim():
        SHIM_DIR.mkdir(parents=True, exist_ok=True)
        library = SHIM_DIR / "libopenal.so"
        if not library.exists() or library.stat().st_mtime < SHIM_SOURCE.stat().st_mtime:
            import subprocess
            subprocess.run(["cc", "-shared", "-fPIC", "-O1", "-o", str(library), str(SHIM_SOURCE), "-ldl"], check=True)

    build_shim()

    def with_wave_output_and_log(private_dir):
        env = with_wave_output(private_dir)
        install = Path(__import__("tomllib").loads((ROOT / ".local" / "config.toml").read_text())["install"]["oracle"])
        env["LD_LIBRARY_PATH"] = f"{SHIM_DIR}:{install}/natives:{install}/jre64/lib/amd64" + (":" + os.environ["LD_LIBRARY_PATH"] if os.environ.get("LD_LIBRARY_PATH") else "")
        env["PZR_OAL_LOG"] = str(out / "openal_calls.log")
        return env

    cap.silent_audio_env = with_wave_output_and_log
    watcher = Watcher(wav)
    watcher.start()
    sys.argv = ["ui_oracle.py", "--accept-tos", "--label", args.label, "--run-id", run_id, "--script", args.scenario, "--seconds", str(args.seconds)]
    status = uio.main()
    time.sleep(2)
    watcher.stop_flag.set()
    report = {"run_id": run_id, "status": status, "videos_opened_utc": {k: datetime.fromtimestamp(v, timezone.utc).isoformat() for k, v in watcher.opened.items()},
              "wav_size_samples": [(round(t, 1), s) for t, s in watcher.sizes[:: max(1, len(watcher.sizes) // 60)]], "audio": analyse(wav), "openal_calls": summarise_calls(out / "openal_calls.log"),
              "alsoft_log_tail": (out / "alsoft.log").read_text(errors="replace").splitlines()[-12:] if (out / "alsoft.log").exists() else []}
    (out / "report.json").write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps({k: report[k] for k in ("status", "videos_opened_utc")}, indent=1))
    print("wave file:", wav, "bytes", wav.stat().st_size if wav.exists() else None)
    return status


if __name__ == "__main__":
    sys.exit(main())
