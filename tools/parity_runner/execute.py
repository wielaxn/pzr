"""Running one harness: its probes, then its compare command, with the flaky retry rule."""
import time
from dataclasses import dataclass
from datetime import datetime, timezone
from pathlib import Path

from .processes import run_logged
from .tree import OLD, engine_out_dir, environment, with_manifest_path


@dataclass
class Outcome:
    name: str
    status: str                  # "pass", "fail", "blocked" or "skipped"
    detail: str = ""
    elapsed_s: float = 0.0
    retried: bool = False
    log: Path | None = None


def fill_placeholders(argv, root, golden_run, tree=OLD):
    """Replaces {golden}, {golden_id}, {root} and {engine_out} (the tree's engine output folder) in one command line."""
    values = {"{root}": str(root), "{golden}": str(golden_run.path) if golden_run else "",
              "{golden_id}": golden_run.run_id if golden_run else "", "{engine_out}": str(engine_out_dir(root, tree))}
    filled = []
    for word in argv:
        for placeholder, value in values.items():
            word = word.replace(placeholder, value)
        filled.append(word)
    return filled


BLOCKED_EXIT = 3                 # a compare command that exits 3 says the check cannot run here (inputs missing)
RESULT_PREFIX = "result: "       # a compare output line with this prefix becomes the harness's one-line detail


def _steps(harness):
    return [("probe", argv) for argv in harness.probes] + [("compare", harness.compare)]


def result_line(log_path):
    """The last `result: ...` line the compare command printed (prefix removed), or an empty string."""
    try:
        lines = log_path.read_text(errors="replace").splitlines()
    except OSError:
        return ""
    found = [line[len(RESULT_PREFIX):].strip() for line in lines if line.startswith(RESULT_PREFIX)]
    return found[-1] if found else ""


def run_once(context, harness, golden_run, log_path, append):
    """Runs the probes then the compare command. Returns (status, detail); status is "pass", "fail" or "blocked".

    Only the compare command can block (exit 3); any non-zero exit of a probe is a failure."""
    first = True
    tree, root = context.tree, context.repo.root
    env = environment(root, tree)
    for label, argv in _steps(harness):
        filled = with_manifest_path(fill_placeholders(argv, root, golden_run, tree), tree)
        code = run_logged(filled, root, log_path, harness.timeout_s, append=append or not first, env=env)
        first = False
        if label == "compare" and code == BLOCKED_EXIT:
            return "blocked", result_line(log_path) or "the compare command reported it cannot run here (exit 3)"
        if code != 0:
            failed = f"{label} failed (exit {code}): {' '.join(argv[:4])}"
            return "fail", f"{failed}; {result_line(log_path)}" if result_line(log_path) else failed
    return "pass", result_line(log_path)


def run_harness(context, assessment):
    """Runs one harness; a known-flaky harness that fails is run once more and a pass then counts (retried)."""
    harness = assessment.harness
    log_path = context.repo.log_dir / f"{harness.name}.log"
    started = time.monotonic()
    status, why = run_once(context, harness, assessment.golden_run, log_path, append=False)
    retried = False
    if status == "fail" and harness.name in context.config.known_flaky:
        retried = True
        status, why = run_once(context, harness, assessment.golden_run, log_path, append=True)
    elapsed = time.monotonic() - started
    return Outcome(harness.name, status, why, elapsed, retried, log_path)


def now_text():
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
