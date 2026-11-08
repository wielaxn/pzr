"""Running a set of harnesses: oracle runs first, one at a time, then the harnesses in parallel."""
from concurrent.futures import ThreadPoolExecutor, as_completed

from .assess import assess
from .execute import Outcome, now_text, run_harness
from .golden import OracleBusy, run_oracle
from .resources import ResourceLocks


def record_outcome(context, assessment, outcome):
    """Writes the result (and, for a pass, the pass record that stands until the key changes) to the state."""
    run = assessment.golden_run
    last = {"result": outcome.status, "at": now_text(), "elapsed_s": round(outcome.elapsed_s, 1),
            "retried": outcome.retried, "key": assessment.key.value, "golden": run.run_id if run else None,
            "detail": outcome.detail, "log": context.repo.relative(outcome.log) if outcome.log else None}
    passed = None
    if outcome.status == "pass":
        passed = {"key": assessment.key.value, "parts": assessment.key.parts, "at": last["at"],
                  "golden": last["golden"]}
    context.store.record(assessment.harness.name, last, passed)


def _golden_outcome(assessment, reason):
    return Outcome(assessment.harness.name, "blocked", reason)


def _start_oracle(context, harness, pinned, scenario):
    log = context.repo.log_dir / f"oracle-{scenario}.log"
    try:
        return run_oracle(context.repo, harness, pinned, log, context.find_game, context.oracle_argv)
    except OracleBusy as error:
        return False, f"refused to start the oracle: {error}"


def _oracle_phase(context, waiting, allow_oracle, emit):
    """Starts one oracle run per missing scenario, serially. Returns (assessments now ready, blocked outcomes)."""
    ready, blocked, by_scenario = [], [], {}
    for assessment in waiting:
        by_scenario.setdefault(assessment.harness.oracle_scenario, []).append(assessment)
    pinned = context.repo.pinned_build()
    for scenario, group in sorted(by_scenario.items()):
        if not allow_oracle:
            hint = f"{group[0].blocked}; use --oracle to start the oracle server"
            blocked += [_golden_outcome(a, hint) for a in group]
            continue
        emit(f"oracle: starting runs for scenario {scenario!r} (one server at a time)")
        most_demanding = max((a.harness for a in group), key=lambda h: h.runs_required)
        ok, detail = _start_oracle(context, most_demanding, pinned, scenario)
        if not ok:
            blocked += [_golden_outcome(a, detail) for a in group]
            continue
        for again in (assess(context, a.harness) for a in group):
            if again.blocked:
                blocked.append(_golden_outcome(again, again.blocked))
            else:
                ready.append(again)
    return ready, blocked


def _run_guarded(context, assessment, locks):
    try:
        with locks.held(assessment.harness.resources):
            return run_harness(context, assessment)
    except Exception as error:  # a runner bug must not hide the other harnesses' results
        return Outcome(assessment.harness.name, "fail", f"runner error: {error!r}")


def _run_parallel(context, ready, jobs, emit, report):
    outcomes, locks = [], ResourceLocks()
    with ThreadPoolExecutor(max_workers=max(1, jobs)) as pool:
        futures = {pool.submit(_run_guarded, context, a, locks): a for a in ready}
        for future in as_completed(futures):
            assessment, outcome = futures[future], future.result()
            record_outcome(context, assessment, outcome)
            outcomes.append(outcome)
            report(outcome)
    return outcomes


def run_assessments(context, assessments, jobs, fresh, allow_oracle, emit, report):
    """Runs the given assessed harnesses. Up-to-date ones are skipped unless `fresh`. Returns all outcomes.

    `emit` prints a progress line; `report(outcome)` prints a harness result as soon as it is known."""
    outcomes, ready, waiting = [], [], []
    for assessment in assessments:
        if assessment.current and not fresh:
            outcomes.append(Outcome(assessment.harness.name, "skipped", "up to date, skipped"))
        elif assessment.golden_missing:
            waiting.append(assessment)
        elif assessment.blocked:
            outcomes.append(_golden_outcome(assessment, assessment.blocked))
        else:
            ready.append(assessment)
    for outcome in outcomes:
        report(outcome)
    if waiting:
        now_ready, blocked = _oracle_phase(context, waiting, allow_oracle, emit)
        ready += now_ready
        for outcome in blocked:
            report(outcome)
        outcomes += blocked
    return outcomes + _run_parallel(context, ready, jobs, emit, report)
