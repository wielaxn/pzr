"""What the net harnesses need to know about the engine workspace they run on: where the engine side writes, which Cargo workspace
builds the examples, where its binaries land, and the verdict file a run leaves.

The runner sets PZR_ENGINE_OUT for every probe and compare command (parity_runner/workspace.py). The reports of a live net
session carry times and packet counts that change from run to run, so the verdict file holds only the outcome of the harness's
checks and nothing that depends on timing.
"""
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
from parity_runner.workspace import WORKSPACE, engine_out  # noqa: E402

VERDICT_FILE = "verdict.json"


def engine_dir(harness):
    """The folder this harness's probes write to."""
    return engine_out(ROOT) / harness


def cargo_manifest_args():
    """`--manifest-path <workspace>/Cargo.toml` (there is no manifest at the repository root)."""
    return ["--manifest-path", f"{WORKSPACE}/Cargo.toml"]


def target_dir():
    """Cargo's target directory for the workspace."""
    try:
        text = subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1", *cargo_manifest_args()], cwd=ROOT,
                              capture_output=True, text=True, check=True).stdout
        return Path(json.loads(text)["target_directory"])
    except (OSError, subprocess.CalledProcessError, ValueError, KeyError):
        return ROOT / WORKSPACE / "target"


def write_verdict(directory, harness, problems):
    """Writes the outcome of the harness's checks next to its reports."""
    verdict = {"harness": harness, "pass": not problems, "problems": sorted(problems)}
    (Path(directory) / VERDICT_FILE).write_text(json.dumps(verdict, indent=2) + "\n")
