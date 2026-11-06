"""Command line: `parity.py [list|status|run] [names...] [options]`. See docs/parity/runner.md."""
import argparse
import os
import sys
import time
from pathlib import Path

import regen_tables  # in tools/, which parity.py and the tests put on the path
from .assess import assess
from .compare_trees import compare_outputs, describe as describe_comparison
from .context import Context
from .crates import CargoError
from .model import COMMANDS, SchemaError, discover, load_runner_config
from .repo import Repo
from .scheduler import run_assessments
from .selection import affected_by, read_changed_files
from .tree import CHOICES, NEW, OLD, default_choice, trees_for

DEFAULT_JOBS = 4
EXIT_FAILED, EXIT_USAGE = 1, 2


def build_parser():
    parser = argparse.ArgumentParser(prog="parity.py", description=__doc__)
    parser.add_argument("words", nargs="*", metavar="[command] [names]",
                        help="command (list, status or run; default run) then harness names")
    parser.add_argument("--list", action="store_true", help="same as the list command")
    parser.add_argument("--status", action="store_true", help="same as the status command")
    parser.add_argument("--all", action="store_true", help="every harness, named_only ones too, ignoring passes")
    parser.add_argument("--failed", action="store_true", help="only the harnesses whose last run failed")
    parser.add_argument("--fresh", action="store_true", help="run the selected harnesses even if up to date")
    parser.add_argument("--changed-files", metavar="FILE", help="only the harnesses these paths can affect")
    parser.add_argument("--oracle", action="store_true",
                        help="start the oracle server when a needed golden run is missing (never otherwise)")
    parser.add_argument("-j", "--jobs", type=int, default=DEFAULT_JOBS, help="harnesses run at once (default 4)")
    parser.add_argument("--tree", choices=CHOICES,
                        help="the source tree: old (crates/, the default; environment PZR_TREE), new (crates1/, harnesses with "
                             "tree_aware = true) or both (old, then new, then the two trees' output files are compared)")
    return parser


def split_words(args):
    """(command, names) from the positional words and the --list/--status flags."""
    words = list(args.words)
    command = "list" if args.list else "status" if args.status else None
    if words and words[0] in COMMANDS:
        explicit = words.pop(0)
        command = command or explicit
    return command or "run", words


def _problems_text(problems):
    return "".join(f"problem: {p}\n" for p in problems)


def select(context, harnesses, args, names):
    """The harness names to act on, in order. Raises SchemaError for an unknown name."""
    unknown = [n for n in names if n not in harnesses]
    if unknown:
        raise SchemaError(f"unknown harness {', '.join(unknown)}; known: {', '.join(sorted(harnesses))}")
    if names:
        return list(names)
    chosen = sorted(harnesses) if args.all else sorted(set(harnesses) - set(context.config.named_only))
    if args.failed:
        state = context.state()["harnesses"]
        chosen = [n for n in chosen if state.get(n, {}).get("last", {}).get("result") == "fail"]
    return chosen


def affected(context, harnesses, args):
    """{name: reason} for --changed-files, or None when the option is not given."""
    if not args.changed_files:
        return None
    graph = context.graph() if any(h.crates for h in harnesses.values()) else None
    return affected_by(harnesses, read_changed_files(args.changed_files), graph)


def describe(harness, config, show_tree=False):
    parts = [harness.tier, f"oracle={harness.oracle_scenario or '-'}", f"crates={','.join(harness.crates) or '-'}"]
    parts += ["tree-aware"] * (show_tree and harness.tree_aware)
    parts += ["named-only"] * (harness.name in config.named_only)
    parts += ["known-flaky"] * (harness.name in config.known_flaky)
    return "  ".join(parts)


def cmd_list(context, harnesses, args, names):
    chosen = select(context, harnesses, args, names) if names else sorted(harnesses)
    hits = affected(context, harnesses, args)
    if hits is not None:
        chosen = [n for n in chosen if n in hits]
    show_tree = args.tree is not None
    for name in chosen:
        reason = f"  <- {hits[name]}" if hits else ""
        print(f"{name}  {describe(harnesses[name], context.config, show_tree)}{reason}")
    if not chosen:
        print("no harness selected")
    return 0


def status_line(context, harness):
    verdict = assess(context, harness)
    last = verdict.last
    seen = f"last {last['result']} {last['at']}" if last else "never run"
    if verdict.current:
        state = "up to date"
    elif verdict.blocked:
        state = f"blocked: {verdict.blocked}"
    else:
        state = "stale: " + "; ".join(verdict.reasons)
    retried = " (retried)" if last and last.get("retried") else ""
    return f"{harness.name}  {state}  [{seen}{retried}]"


def cmd_status(context, harnesses, args, names):
    chosen = select(context, harnesses, args, names) if names else sorted(harnesses)
    for name in chosen:
        print(status_line(context, harnesses[name]))
    return 0


def format_outcome(outcome, config):
    label = {"pass": "PASS", "fail": "FAIL", "blocked": "BLOCKED", "skipped": "SKIP"}[outcome.status]
    extra = f" ({outcome.elapsed_s:.1f}s)" if outcome.status in ("pass", "fail") else ""
    detail = f": {outcome.detail}" if outcome.detail else ""
    retried = " RETRIED" if outcome.retried else ""
    log = f"  log {outcome.log}" if outcome.status in ("fail", "blocked") and outcome.log else ""
    return f"{label}{retried} {outcome.name}{extra}{detail}{log}"


def print_summary(outcomes, config, elapsed):
    count = lambda status: sum(1 for o in outcomes if o.status == status)  # noqa: E731
    for outcome in outcomes:
        if outcome.retried:
            reason = config.known_flaky.get(outcome.name, "")
            verdict = "passed on the rerun" if outcome.status == "pass" else "failed again on the rerun"
            print(f"RETRIED {outcome.name}: failed once, {verdict} (known flaky: {reason})")
    print(f"summary: {count('pass')} passed, {count('fail')} failed, {count('blocked')} blocked, "
          f"{count('skipped')} skipped ({len(outcomes)} harnesses, {elapsed:.1f}s)")


def run_chosen(context, harnesses, args, names):
    """Runs the selected harnesses and prints the results and the summary. Returns the outcomes, or None when none was selected."""
    chosen = select(context, harnesses, args, names)
    hits = affected(context, harnesses, args)
    if hits is not None and not names:
        chosen = [n for n in chosen if n in hits]
    if not chosen:
        print("nothing to run")
        return None
    started = time.monotonic()
    regen_tables.ensure_present(context.repo.root)     # generated inputs (tests/sim/cases) are not committed
    assessments = [assess(context, harnesses[n]) for n in chosen]
    emit = lambda text: print(text, flush=True)  # noqa: E731
    outcomes = run_assessments(context, assessments, args.jobs, args.fresh or args.all, args.oracle, emit,
                               lambda o: emit(format_outcome(o, context.config)))
    print_summary(outcomes, context.config, time.monotonic() - started)
    return outcomes


def run_failed(outcomes):
    return outcomes is not None and not all(o.status in ("pass", "skipped") for o in outcomes)


def cmd_run(context, harnesses, args, names):
    return EXIT_FAILED if run_failed(run_chosen(context, harnesses, args, names)) else 0


COMMAND_FUNCTIONS = {"list": cmd_list, "status": cmd_status, "run": cmd_run}


def default_root():
    return Path(os.environ.get("PARITY_ROOT") or Path(__file__).resolve().parents[2])


def tree_view(harnesses, tree, names, several):
    """(harnesses, names) as `tree` runs them. The old tree runs everything as written; the new tree runs the harnesses that
    declare tree_aware = true, with their [runner.new] overrides. A name that cannot run on the new tree is an error when the
    new tree is the only one asked for, and a printed note when both are."""
    if tree is OLD:
        return harnesses, list(names)
    view = {name: harness.for_tree(tree) for name, harness in harnesses.items() if harness.tree_aware}
    skipped = [n for n in names if n in harnesses and n not in view]
    if skipped and not several:
        raise SchemaError(f"harness {', '.join(skipped)} is not tree-aware yet (no tree_aware = true in its scenario.toml), "
                          f"so it runs on the old tree only")
    for name in skipped:
        print(f"NEW-SKIP {name}: not tree-aware yet, runs on the old tree only")
    return view, [n for n in names if n not in skipped]


def context_for(tree, root, config, context, contexts):
    """The Context of a tree: a test's own, or one built for the repository."""
    given = (contexts or {}).get(tree.name) or (context if tree is OLD else None)
    return given or Context(Repo(root, tree=tree), config)


def compare_phase(root, harnesses, outcomes_by_tree):
    """`--tree both`: compares the two trees' output files for every harness that passed (or was up to date) on both."""
    print("== the two trees' output files")
    old, new = outcomes_by_tree.get(OLD.name) or [], outcomes_by_tree.get(NEW.name) or []
    ok = {"pass", "skipped"}
    both = sorted({o.name for o in old if o.status in ok} & {o.name for o in new if o.status in ok})
    results = [compare_outputs(root, harnesses[name]) for name in both]
    for result in results:
        print(describe_comparison(result))
    equal = sum(1 for r in results if r.equal)
    print(f"trees: {equal} of {len(results)} compared harnesses have equal output files")
    return EXIT_FAILED if any(r.declared and not r.equal for r in results) else 0


def run_trees(trees, command, names, args, root, harnesses, config, context, contexts):
    code, outcomes_by_tree = 0, {}
    for tree in trees:
        view, tree_names = tree_view(harnesses, tree, names, len(trees) > 1)
        ctx = context_for(tree, root, config, context, contexts)
        if len(trees) > 1:
            print(f"== tree {tree.name}")
        if names and not tree_names:
            print("nothing to run on this tree")      # every name given is one this tree cannot run
            continue
        if command == "run":
            outcomes = run_chosen(ctx, view, args, tree_names)
            outcomes_by_tree[tree.name] = outcomes
            code = code or (EXIT_FAILED if run_failed(outcomes) else 0)
        else:
            code = COMMAND_FUNCTIONS[command](ctx, view, args, tree_names) or code
    if command == "run" and len(trees) == 2:
        code = compare_phase(root, harnesses, outcomes_by_tree) or code
    return code


def main(argv=None, root=None, context=None, contexts=None):
    args = build_parser().parse_args(argv)
    command, names = split_words(args)
    root = root or default_root()
    repo = Repo(root)
    try:
        trees = trees_for(args.tree or default_choice())
        harnesses, problems = discover(repo.parity_dir)
        config = load_runner_config(repo.parity_dir / "runner.toml")
        sys.stderr.write(_problems_text(problems))
        code = run_trees(trees, command, names, args, root, harnesses, config, context, contexts)
    except (SchemaError, CargoError, ValueError, OSError) as error:
        print(f"error: {error}", file=sys.stderr)
        return EXIT_USAGE
    return code or (EXIT_FAILED if problems else 0)
