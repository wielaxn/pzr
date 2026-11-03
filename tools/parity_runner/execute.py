"""Running one harness: its probes, then its compare command, with the flaky retry rule."""
import time
from dataclasses import dataclass
from datetime import datetime, timezone
from pathlib import Path

from .processes import run_logged


@dataclass
class Outcome:
    name: str
    status: str                  # "pass", "fail", "blocked" or "skipped"
    detail: str = ""
    elapsed_s: float = 0.0
    retried: bool = False
    log: Path | None = None


def fill_placeholders(argv, root, golden_run):
    """Replaces {golden}, {golden_id} and {root} in one command line."""
    values = {"{root}": str(root), "{golden}": str(golden_run.path) if golden_run else "",
              "{golden_id}": golden_run.run_id if golden_run else ""}
    filled = []
    for word in argv:
        for placeholder, value in values.items():
            word = word.replace(placeholder, value)
        filled.append(word)
    return filled


def _steps(harness):
    return [("probe", argv) for argv in harness.probes] + [("compare", harness.compare)]


def run_once(context, harness, golden_run, log_path, append):
    """Runs the probes then the compare command. Returns (ok, what failed)."""
    first = True
    for label, argv in _steps(harness):
        filled = fill_placeholders(argv, context.repo.root, golden_run)
        code = run_logged(filled, context.repo.root, log_path, harness.timeout_s, append=append or not first)
        first = False
        if code != 0:
            return False, f"{label} failed (exit {code}): {' '.join(argv[:4])}"
    return True, ""


def run_harness(context, assessment):
    """Runs one harness; a known-flaky harness that fails is run once more and a pass then counts (retried)."""
    harness = assessment.harness
    log_path = context.repo.log_dir / f"{harness.name}.log"
    started = time.monotonic()
    ok, why = run_once(context, harness, assessment.golden_run, log_path, append=False)
    retried = False
    if not ok and harness.name in context.config.known_flaky:
        retried = True
        ok, why = run_once(context, harness, assessment.golden_run, log_path, append=True)
    elapsed = time.monotonic() - started
    return Outcome(harness.name, "pass" if ok else "fail", why, elapsed, retried, log_path)


def now_text():
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
