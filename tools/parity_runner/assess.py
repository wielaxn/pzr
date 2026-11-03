"""Is a harness up to date? Combines the key, the recorded pass and the golden run into one verdict."""
from dataclasses import dataclass

from .golden import check_golden
from .keys import compute_key, explain_change


@dataclass(frozen=True)
class Assessment:
    harness: object
    key: object                 # Key for the current files
    golden_run: object | None
    blocked: str | None         # why it cannot run now (no golden run, unknown crate)
    golden_missing: bool        # blocked because the golden runs are missing: an oracle run would help
    current: bool               # a recorded pass matches the key
    reasons: tuple              # why it is not current (empty when current)
    last: dict | None           # the most recent result record


def assess(context, harness):
    """Compares the harness's current key with its recorded pass."""
    pinned = context.repo.pinned_build()
    golden = check_golden(context.repo, harness, pinned)
    graph = context.graph() if harness.crates else None
    key = compute_key(context.repo, harness, graph, pinned, golden.run)
    entry = context.state()["harnesses"].get(harness.name, {})
    passed, last = entry.get("pass"), entry.get("last")
    blocked = golden.problem or _unknown_crates(graph, harness)
    if blocked:
        return Assessment(harness, key, golden.run, blocked, bool(golden.problem), False, (blocked,), last)
    if passed and passed.get("key") == key.value:
        return Assessment(harness, key, golden.run, None, False, True, (), last)
    reasons = _stale_reasons(passed, key, last)
    return Assessment(harness, key, golden.run, None, False, False, reasons, last)


def _unknown_crates(graph, harness):
    unknown = graph.unknown(harness.crates) if graph else []
    if unknown:
        return f"scenario.toml names crates the workspace does not have: {', '.join(unknown)}"
    return None


def _stale_reasons(passed, key, last):
    if passed:
        return tuple(explain_change(passed.get("parts", {}), key.parts)) or ("inputs changed",)
    if last and last.get("result") != "pass":
        return (f"last run {last.get('result')} and no recorded pass",)
    return ("no recorded pass",)
