"""Tests for tools/parity.py and tools/parity_runner/ (docs/parity/runner.md). Standard library only.

Run: python3 -m unittest tests/test_parity_runner.py
Every test builds a throwaway repository under a temporary folder; no game, oracle server or cargo build runs.
"""
import json
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPO / "tools"))
sys.path.insert(0, str(Path(__file__).resolve().parent))

from parity_fixture import BUILD, JAR, PYTHON, Fixture, command  # noqa: E402
from parity_runner import golden, keys, selection, state, tree  # noqa: E402
from parity_runner.crates import CrateGraph  # noqa: E402
from parity_runner.model import SchemaError, discover, load_runner_config, parse_harness  # noqa: E402
from parity_runner.repo import Repo  # noqa: E402

class FixtureTestCase(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.fx = Fixture(tmp.name)


class SchemaTests(FixtureTestCase):
    def test_valid_harness_is_discovered_with_every_field(self):
        self.fx.harness("alpha", crates=["pz-data"], inputs=["spec/a.md"], scenario="items", runs_required=2)
        found, problems = discover(self.fx.root / "tools/parity")
        self.assertEqual(problems, [])
        harness = found["alpha"]
        self.assertEqual((harness.tier, harness.crates, harness.inputs), ("exact", ("pz-data",), ("spec/a.md",)))
        self.assertEqual((harness.oracle_scenario, harness.runs_required), ("items", 2))
        self.assertEqual(len(harness.probes), 1)

    def test_problems_are_reported_per_harness_and_do_not_hide_the_others(self):
        self.fx.harness("good")
        self.fx.write("tools/parity/bad/scenario.toml", '[harness]\nname = "bad"\ntier = "exact"\n')
        found, problems = discover(self.fx.root / "tools/parity")
        self.assertEqual(list(found), ["good"])
        self.assertEqual(len(problems), 1)
        self.assertIn("compare", problems[0])

    def test_schema_errors(self):
        folder = self.fx.root / "tools/parity/x"
        base = {"harness": {"name": "x", "tier": "exact"}, "runner": {"compare": "true"}}
        cases = {
            "name differs from folder": {**base, "harness": {"name": "y", "tier": "exact"}},
            "unknown tier": {**base, "harness": {"name": "x", "tier": "loose"}},
            "reserved name": None,
            "absolute input": {**base, "runner": {"compare": "true", "inputs": ["/etc/passwd"]}},
            "input leaving the repo": {**base, "runner": {"compare": "true", "inputs": ["../x"]}},
            "empty probe": {**base, "runner": {"compare": "true", "probes": [" "]}},
            "bad runs_required": {**base, "oracle": {"scenario": "s", "runs_required": 0}},
        }
        for label, data in cases.items():
            with self.subTest(label):
                if data is None:
                    with self.assertRaises(SchemaError):
                        parse_harness(self.fx.root / "tools/parity/run", {**base, "harness": {"name": "run", "tier": "exact"}})
                else:
                    with self.assertRaises(SchemaError):
                        parse_harness(folder, data)

    def test_runner_config_needs_a_reason_for_every_entry(self):
        path = self.fx.write("tools/parity/runner.toml",
                             '[[known_flaky]]\nname = "a"\nreason = "timing"\n[[named_only]]\nname = "b"\nreason = "slow"\n')
        config = load_runner_config(path)
        self.assertEqual((config.known_flaky, config.named_only), ({"a": "timing"}, {"b": "slow"}))
        path.write_text('[[known_flaky]]\nname = "a"\n')
        with self.assertRaises(SchemaError):
            load_runner_config(path)

    def test_the_real_data_items_scenario_follows_the_schema(self):
        found, problems = discover(REPO / "tools/parity")
        self.assertEqual(problems, [])
        harness = found["data_items"]
        self.assertEqual((harness.oracle_scenario, harness.crates), ("items_dump", ("pz-items",)))
        self.assertIn("{golden}", " ".join(harness.compare))

    def test_the_real_runner_config_loads(self):
        config = load_runner_config(REPO / "tools/parity/runner.toml")
        found, _ = discover(REPO / "tools/parity")
        for name in [*config.known_flaky, *config.named_only]:
            self.assertIn(name, found, "runner.toml names a harness that does not exist")


class CrateGraphTests(FixtureTestCase):
    def test_closure_follows_dependencies_and_ignores_outside_crates(self):
        graph = self.fx.graph()
        self.assertEqual(graph.closure(["pz-sim"]), {"pz-sim", "pz-data", "pz-core"})
        self.assertEqual(graph.closure(["pz-core"]), {"pz-core"})
        self.assertEqual(graph.unknown(["pz-core", "nope"]), ["nope"])

    def test_package_of_picks_the_deepest_folder(self):
        graph = self.fx.graph()
        self.assertEqual(graph.package_of("crates/data/examples/probe/main.rs"), "pz-data")
        self.assertIsNone(graph.package_of("crates/database/x.rs"))
        self.assertIsNone(graph.package_of("docs/x.md"))

    def test_source_files_skip_build_output(self):
        self.fx.write("crates/core/target/junk.rs", "x")
        names = [p.name for p in self.fx.graph().source_files("pz-core")]
        self.assertEqual(sorted(names), ["Cargo.toml", "lib.rs"])

    def test_the_real_workspace_graph_has_data_depending_on_core(self):
        try:
            graph = CrateGraph.load(REPO)
        except Exception as error:  # cargo missing: nothing to check here
            self.skipTest(str(error))
        self.assertIn("pz-core", graph.closure(["pz-data"]))
        self.assertNotIn("pz-data", graph.closure(["pz-core"]))


class SelectionTests(FixtureTestCase):
    def affected(self, *paths):
        self.fx.harness("data_h", crates=["pz-data"], inputs=["spec/data/", "extra/*.tsv"], scenario="items")
        self.fx.harness("core_h", crates=["pz-core"])
        self.fx.harness("plain", crates=[])
        found, _ = discover(self.fx.root / "tools/parity")
        return selection.affected_by(found, list(paths), self.fx.graph())

    def test_a_dependency_change_reaches_the_dependent_harness_only(self):
        hits = self.affected("crates/core/src/lib.rs")
        self.assertEqual(sorted(hits), ["core_h", "data_h"])
        self.assertIn("dependency", hits["data_h"])

    def test_a_dependent_crate_change_does_not_reach_a_harness_of_its_dependency(self):
        self.assertEqual(sorted(self.affected("crates/data/src/lib.rs")), ["data_h"])
        self.assertEqual(self.affected("crates/sim/src/lib.rs"), {})

    def test_harness_folder_and_declared_inputs(self):
        self.assertEqual(sorted(self.affected("tools/parity/plain/compare.py")), ["plain"])
        self.assertEqual(sorted(self.affected("spec/data/item-scripts.md")), ["data_h"])
        self.assertEqual(sorted(self.affected("./extra/keys.tsv")), ["data_h"])
        self.assertEqual(self.affected("extra/keys.txt", "docs/readme.md"), {})

    def test_shared_files_select_the_harnesses_they_affect(self):
        self.assertEqual(sorted(self.affected("Cargo.lock")), ["core_h", "data_h"])
        self.assertEqual(sorted(self.affected("research-lock.json")), ["core_h", "data_h", "plain"])
        self.assertEqual(sorted(self.affected("tools/parity_runner/keys.py")), ["core_h", "data_h", "plain"])
        self.assertEqual(sorted(self.affected("tools/oracle/run.py")), ["data_h"])

    def test_changed_file_list_ignores_blank_lines_and_comments(self):
        path = self.fx.write("changed.txt", "# c\n\ncrates/core/src/lib.rs\n  docs/x.md  \n")
        self.assertEqual(selection.read_changed_files(path), ["crates/core/src/lib.rs", "docs/x.md"])


class KeyTests(FixtureTestCase):
    def key(self, harness_name="h"):
        found, _ = discover(self.fx.root / "tools/parity")
        repo = Repo(self.fx.root)
        run = golden.check_golden(repo, found[harness_name], repo.pinned_build()).run
        return keys.compute_key(repo, found[harness_name], self.fx.graph(), repo.pinned_build(), run)

    def setUp(self):
        super().setUp()
        self.fx.harness("h", crates=["pz-data"], inputs=["spec/a.md"], scenario="items")
        self.fx.write("spec/a.md", "v1")
        self.fx.golden_run("items", "20261103T000000Z-aaaaaa")

    def test_key_is_stable_and_changes_with_each_group(self):
        before = self.key()
        self.assertEqual(self.key().value, before.value)
        changes = {
            "harness": lambda: self.fx.write("tools/parity/h/compare.py", "x"),
            "inputs": lambda: self.fx.write("spec/a.md", "v2"),
            "crates (declared)": lambda: self.fx.write("crates/data/src/lib.rs", "// v2\n"),
            "crates (dependency)": lambda: self.fx.write("crates/core/src/lib.rs", "// v2\n"),
            "golden run": lambda: self.fx.golden_run("items", "20261103T000001Z-bbbbbb"),
            "pinned build": lambda: (self.fx.root / "research-lock.json").write_text(json.dumps(
                {"steam_build_id": "2", "jar": {"sha256": JAR}})),
        }
        for label, change in changes.items():
            with self.subTest(label):
                previous = self.key().value
                change()
                self.assertNotEqual(self.key().value, previous)

    def test_unrelated_files_do_not_change_the_key(self):
        before = self.key().value
        self.fx.write("crates/sim/src/lib.rs", "// other\n")
        self.fx.write("docs/x.md", "x")
        self.fx.write("research-lock.json", json.dumps(
            {"steam_build_id": BUILD, "jar": {"sha256": JAR}, "game_version_constant": "42.22", "note": "edited"}))
        self.assertEqual(self.key().value, before)

    def test_explanation_names_the_changed_file(self):
        old = self.key()
        self.fx.write("crates/core/src/lib.rs", "// v2\n")
        reasons = keys.explain_change(old.parts, self.key().parts)
        self.assertEqual(reasons, ["crates changed: crates/core/src/lib.rs"])


class GoldenTests(FixtureTestCase):
    def check(self, runs_required=1):
        self.fx.harness("h", scenario="items", runs_required=runs_required)
        found, _ = discover(self.fx.root / "tools/parity")
        repo = Repo(self.fx.root)
        return golden.check_golden(repo, found["h"], repo.pinned_build())

    def test_latest_valid_run_for_the_pinned_build_wins(self):
        self.fx.golden_run("items", "20261103T010000Z-aa")
        self.fx.golden_run("items", "20261103T030000Z-cc")
        self.fx.golden_run("items", "20261103T020000Z-bb")
        self.assertEqual(self.check().run.run_id, "20261103T030000Z-cc")

    def test_invalid_other_build_and_discarded_runs_are_skipped(self):
        self.fx.golden_run("items", "20261103T010000Z-aa")
        self.fx.golden_run("items", "20261103T020000Z-bb", valid=False)
        self.fx.golden_run("items", "20261103T030000Z-cc", build="1")
        self.fx.golden_run("items", "20261103T040000Z-dd", jar="other")
        self.fx.golden_run("items", "20261103T050000Z-ee", discarded=True)
        self.assertEqual(self.check().run.run_id, "20261103T010000Z-aa")

    def test_a_run_without_snapshots_or_with_broken_meta_is_skipped(self):
        self.fx.golden_run("items", "20261103T010000Z-aa")
        self.fx.golden_run("items", "20261103T020000Z-bb")
        (self.fx.root / ".local/golden/items/20261103T020000Z-bb/snapshots.jsonl").unlink()
        self.fx.write(".local/golden/items/20261103T030000Z-cc/meta.json", "{not json")
        self.assertEqual(self.check().run.run_id, "20261103T010000Z-aa")

    def test_no_run_or_too_few_runs_is_a_problem(self):
        self.assertIsNone(self.check().run)
        self.assertIn("0 of 1", self.check().problem)
        self.fx.golden_run("items", "20261103T010000Z-aa")
        self.assertIsNone(self.check().problem)
        self.assertIn("1 of 2", self.check(runs_required=2).problem)

    def test_a_harness_without_a_scenario_needs_no_golden(self):
        self.fx.harness("plain")
        found, _ = discover(self.fx.root / "tools/parity")
        repo = Repo(self.fx.root)
        self.assertEqual(golden.check_golden(repo, found["plain"], repo.pinned_build()), golden.GoldenCheck(None, None))

    def test_golden_root_comes_from_the_local_config(self):
        self.fx.write(".local/config.toml", '[scratch]\ngolden = "/somewhere/golden"\n')
        self.assertEqual(Repo(self.fx.root).golden_root, Path("/somewhere/golden"))


class StateTests(FixtureTestCase):
    def test_record_load_round_trip_leaves_no_temp_files(self):
        store = state.StateStore(self.fx.root / "st")
        store.record("a", {"result": "pass"}, {"key": "k"})
        store.record("b", {"result": "fail"}, None)
        data = store.load()
        self.assertEqual(data["harnesses"]["a"]["pass"], {"key": "k"})
        self.assertNotIn("pass", data["harnesses"]["b"])
        self.assertEqual(sorted(p.name for p in (self.fx.root / "st").iterdir()), ["state.json", "state.lock"])

    def test_a_corrupt_state_file_reads_as_empty(self):
        store = state.StateStore(self.fx.root / "st")
        self.fx.write("st/state.json", "{broken")
        self.assertEqual(store.load()["harnesses"], {})
        store.record("a", {"result": "pass"}, {"key": "k"})
        self.assertIn("a", store.load()["harnesses"])


class RunTests(FixtureTestCase):
    def test_pass_is_cached_until_a_dependency_changes(self):
        self.fx.harness("h", crates=["pz-data"])
        code, out = self.fx.run("run", "h")
        self.assertEqual(code, 0)
        self.assertIn("PASS h", out)
        self.assertIn("1 passed", out)
        code, out = self.fx.run("run", "h")
        self.assertIn("SKIP h: up to date, skipped", out)
        self.assertEqual(self.fx.runs(), ["h"])
        self.fx.write("crates/core/src/lib.rs", "// v2\n")
        _, status = self.fx.run("status")
        self.assertIn("stale: crates changed: crates/core/src/lib.rs", status)
        self.fx.run("run", "h")
        self.assertEqual(self.fx.runs(), ["h", "h"])

    def test_fresh_reruns_an_up_to_date_harness(self):
        self.fx.harness("h")
        self.fx.run("run", "h")
        _, out = self.fx.run("run", "h", "--fresh")
        self.assertIn("PASS h", out)
        self.assertEqual(self.fx.runs(), ["h", "h"])

    def test_a_failing_compare_fails_the_run_and_clears_the_pass(self):
        self.fx.harness("h", compare=command("import sys; print('mismatch'); sys.exit(1)"))
        code, out = self.fx.run("run", "h")
        self.assertEqual(code, 1)
        self.assertIn("FAIL h", out)
        self.assertIn("1 failed", out)
        self.assertIn("mismatch", (self.fx.root / ".local/parity-runner/logs/h.log").read_text())
        self.assertIn("last fail", self.fx.run("status")[1])

    def test_a_failing_probe_stops_before_compare(self):
        marker = self.fx.root / "compared"
        self.fx.harness("h", probes=[command("import sys; sys.exit(3)")],
                        compare=command("import sys,pathlib; pathlib.Path(sys.argv[1]).write_text('x')", str(marker)))
        code, out = self.fx.run("run", "h")
        self.assertEqual(code, 1)
        self.assertIn("probe failed (exit 3)", out)
        self.assertFalse(marker.exists())

    def test_default_run_takes_stale_harnesses_and_skips_named_only(self):
        self.fx.harness("a")
        self.fx.harness("slow")
        self.fx.write("tools/parity/runner.toml", '[[named_only]]\nname = "slow"\nreason = "takes long"\n')
        _, out = self.fx.run("run")
        self.assertEqual(self.fx.runs(), ["a"])
        self.assertIn("summary: 1 passed", out)
        self.fx.run("run", "slow")
        self.assertEqual(self.fx.runs(), ["a", "slow"])
        self.fx.run("run", "--all")
        self.assertEqual(sorted(self.fx.runs()), ["a", "a", "slow", "slow"])

    def test_failed_selects_only_the_harnesses_that_failed_last_time(self):
        self.fx.harness("ok")
        self.fx.harness("bad", compare=command("import sys; sys.exit(1)"))
        self.fx.run("run")
        code, out = self.fx.run("run", "--failed")
        self.assertIn("FAIL bad", out)
        self.assertNotIn(" ok", out)
        self.assertEqual(code, 1)

    def test_unknown_harness_name_is_a_usage_error(self):
        self.fx.harness("h")
        code, _ = self.fx.run("run", "nope")
        self.assertEqual(code, 2)

    def test_known_flaky_harness_is_rerun_once_and_shown_as_retried(self):
        self.fx.harness("flaky", probes=[self.fx.probe("flaky", fail_first=True)])
        self.fx.write("tools/parity/runner.toml", '[[known_flaky]]\nname = "flaky"\nreason = "timing"\n')
        code, out = self.fx.run("run", "flaky")
        self.assertEqual(code, 0)
        self.assertIn("PASS RETRIED flaky", out)
        self.assertIn("RETRIED flaky: failed once, passed on the rerun (known flaky: timing)", out)
        self.assertEqual(self.fx.runs(), ["flaky", "flaky"])

    def test_a_harness_not_listed_as_flaky_is_never_retried(self):
        self.fx.harness("h", probes=[self.fx.probe("h", fail_first=True)])
        code, out = self.fx.run("run", "h")
        self.assertEqual(code, 1)
        self.assertEqual(self.fx.runs(), ["h"])
        self.assertNotIn("RETRIED", out)

    def test_a_compare_that_exits_3_is_blocked_not_failed_and_leaves_no_pass(self):
        compare = command("print('result: 0 of 4 groups compared, no golden run'); import sys; sys.exit(3)")
        self.fx.harness("needs_inputs", compare=compare)
        code, out = self.fx.run("run", "needs_inputs")
        self.assertEqual(code, 1)
        self.assertIn("BLOCKED needs_inputs: 0 of 4 groups compared, no golden run", out)
        self.assertNotIn("FAIL", out)
        _, status = self.fx.run("status", "needs_inputs")
        self.assertNotIn("up to date", status)

    def test_the_last_result_line_of_a_compare_is_shown_with_pass_and_fail(self):
        for name, exit_code, label in (("good", 0, "PASS"), ("bad", 1, "FAIL")):
            compare = command(f"print('noise'); print('result: 7 of 7 cases'); import sys; sys.exit({exit_code})")
            self.fx.harness(name, compare=compare)
            _, out = self.fx.run("run", name)
            self.assertIn(f"{label} {name}", out)
            self.assertIn("7 of 7 cases", out)

    def test_a_flaky_harness_that_fails_twice_fails(self):
        self.fx.harness("flaky", compare=command("import sys; sys.exit(1)"))
        self.fx.write("tools/parity/runner.toml", '[[known_flaky]]\nname = "flaky"\nreason = "timing"\n')
        code, out = self.fx.run("run", "flaky")
        self.assertEqual(code, 1)
        self.assertIn("failed again on the rerun", out)

    def test_independent_harnesses_run_concurrently(self):
        # Each probe waits for the other's marker, so both pass only if they run at the same time.
        code = ("import sys,time,pathlib\nme,other=map(pathlib.Path,sys.argv[1:3]); me.write_text('x')\n"
                "end=time.time()+20\nwhile not other.exists():\n    time.sleep(0.05)\n    if time.time()>end: sys.exit(1)\n")
        a, b = self.fx.root / "mark_a", self.fx.root / "mark_b"
        self.fx.harness("a", probes=[command(code, str(a), str(b))])
        self.fx.harness("b", probes=[command(code, str(b), str(a))])
        code_, out = self.fx.run("run", "-j", "2")
        self.assertEqual(code_, 0, out)

    def test_changed_files_select_what_runs(self):
        self.fx.harness("data_h", crates=["pz-data"])
        self.fx.harness("sim_h", crates=["pz-sim"])
        changed = self.fx.write("changed.txt", "crates/core/src/lib.rs\n")
        code, out = self.fx.run("list", "--changed-files", str(changed))
        self.assertIn("data_h", out)
        self.assertIn("sim_h", out)
        self.assertIn("crate pz-core (a dependency of pz-data) changed", out)
        changed.write_text("crates/sim/src/lib.rs\n")
        _, out = self.fx.run("--changed-files", str(changed), "--list")
        self.assertNotIn("data_h", out)
        self.assertIn("sim_h", out)
        self.fx.run("run", "--changed-files", str(changed))
        self.assertEqual(self.fx.runs(), ["sim_h"])

    def test_list_and_status_flags(self):
        self.fx.harness("h", crates=["pz-core"], scenario="items")
        _, out = self.fx.run("--list")
        self.assertIn("h  exact  oracle=items  crates=pz-core", out)
        _, out = self.fx.run("--status")
        self.assertIn("h  blocked: 0 of 1 required valid golden runs", out)

    def test_a_declared_crate_the_workspace_lacks_blocks_the_harness(self):
        self.fx.harness("h", crates=["pz-missing"])
        code, out = self.fx.run("run", "h")
        self.assertEqual(code, 1)
        self.assertIn("BLOCKED h", out)
        self.assertIn("pz-missing", out)


class OracleTests(FixtureTestCase):
    def setUp(self):
        super().setUp()
        self.calls = self.fx.root / "oracle-calls.log"
        code = ("import sys,pathlib,json,time\ngold,scenario,calls=sys.argv[1:4]\n"
                "start=time.time(); time.sleep(0.2)\n"
                "run=pathlib.Path(gold)/scenario/('2026110%d-%s' % (len(list((pathlib.Path(gold)/scenario).glob('*'))) if (pathlib.Path(gold)/scenario).exists() else 0, 'aa'))\n"
                "run.mkdir(parents=True)\n"
                f"(run/'meta.json').write_text(json.dumps({{'scenario':scenario,'build_id':'{BUILD}','jar_sha256':'{JAR}','valid':True}}))\n"
                "(run/'snapshots.jsonl').write_text('{}\\n')\n"
                "open(calls,'a').write('%s %.3f %.3f\\n' % (scenario,start,time.time()))\n")
        self.script = self.fx.write("fake_oracle.py", code)
        self.argv = lambda repo, harness: [PYTHON, str(self.script), str(repo.golden_root),
                                           harness.oracle_scenario, str(self.calls)]
        self.fx.harness("h", scenario="items", compare=command(
            "import sys,pathlib; sys.exit(0 if (pathlib.Path(sys.argv[1])/'snapshots.jsonl').exists() else 1)", "{golden}"))

    def context(self, find_game=lambda: []):
        return self.fx.context(find_game=find_game, oracle_argv=self.argv)

    def test_without_the_oracle_flag_a_missing_golden_run_blocks_and_starts_nothing(self):
        code, out = self.fx.run("run", "h", context=self.context())
        self.assertEqual(code, 1)
        self.assertIn("BLOCKED h", out)
        self.assertIn("use --oracle", out)
        self.assertFalse(self.calls.exists())
        self.assertEqual(self.fx.runs(), [])

    def test_with_the_oracle_flag_the_missing_run_is_made_and_compared(self):
        code, out = self.fx.run("run", "h", "--oracle", context=self.context())
        self.assertEqual(code, 0, out)
        self.assertEqual(len(self.calls.read_text().splitlines()), 1)
        self.assertIn("PASS h", out)
        _, again = self.fx.run("run", "h", "--oracle", context=self.context())
        self.assertIn("up to date, skipped", again)
        self.assertEqual(len(self.calls.read_text().splitlines()), 1, "no second oracle run when a golden exists")

    def test_an_existing_valid_golden_run_is_used_even_with_the_oracle_flag(self):
        self.fx.golden_run("items", "20261103T010000Z-aa")
        code, _ = self.fx.run("run", "h", "--oracle", context=self.context())
        self.assertEqual(code, 0)
        self.assertFalse(self.calls.exists())

    def test_runs_required_starts_as_many_runs_as_are_missing(self):
        self.fx.harness("two", scenario="pair", runs_required=2)
        self.fx.golden_run("pair", "20261103T010000Z-aa")
        self.fx.run("run", "two", "--oracle", context=self.context())
        self.assertEqual(len(self.calls.read_text().splitlines()), 1)

    def test_a_running_game_process_makes_the_runner_refuse(self):
        context = self.context(find_game=lambda: ["java -cp zombie/network/GameServer"])
        code, out = self.fx.run("run", "h", "--oracle", context=context)
        self.assertEqual(code, 1)
        self.assertIn("refused to start the oracle", out)
        self.assertFalse(self.calls.exists())

    def test_a_failed_oracle_run_blocks_the_harness(self):
        broken = lambda repo, harness: [PYTHON, "-c", "import sys; sys.exit(4)"]  # noqa: E731
        context = self.fx.context(oracle_argv=broken)
        code, out = self.fx.run("run", "h", "--oracle", context=context)
        self.assertEqual(code, 1)
        self.assertIn("failed (exit 4)", out)
        self.assertEqual(self.fx.runs(), [])

    def test_oracle_runs_for_different_scenarios_never_overlap(self):
        self.fx.harness("g", scenario="other")
        self.fx.run("run", "--oracle", "-j", "4", context=self.context())
        spans = sorted((float(a), float(b)) for _, a, b in (line.split() for line in self.calls.read_text().splitlines()))
        self.assertEqual(len(spans), 2)
        self.assertLessEqual(spans[0][1], spans[1][0])

    def test_a_held_oracle_lock_refuses(self):
        with golden.OracleLock(self.fx.root / ".local/parity-runner/oracle.lock"):
            with self.assertRaises(golden.OracleBusy):
                with golden.OracleLock(self.fx.root / ".local/parity-runner/oracle.lock"):
                    pass

    def test_pgrep_patterns_do_not_match_their_own_command_line(self):
        for pattern in golden.GAME_PROCESS_PATTERNS:
            self.assertIn("[", pattern)
        self.assertIsInstance(golden.running_game_processes(), list)
        self.assertEqual(golden.running_game_processes(pgrep="no-such-pgrep-binary"), [])


if __name__ == "__main__":
    unittest.main()


class TreeHelperTests(unittest.TestCase):
    def test_a_cargo_command_gets_the_manifest_of_the_new_tree_after_its_subcommand(self):
        add = lambda argv: tree.with_manifest_path(argv, tree.NEW)  # noqa: E731
        self.assertEqual(add(["cargo", "run", "-p", "pz-sim", "--example", "x", "--", "--out", "o"]),
                         ["cargo", "run", "--manifest-path", "crates1/Cargo.toml", "-p", "pz-sim", "--example", "x", "--",
                          "--out", "o"])
        self.assertEqual(add(["env", "A=b", "cargo", "test", "-p", "pz-x", "--", "--nocapture"]),
                         ["env", "A=b", "cargo", "test", "--manifest-path", "crates1/Cargo.toml", "-p", "pz-x", "--",
                          "--nocapture"])

    def test_other_commands_and_the_old_tree_are_left_alone(self):
        argv = ["cargo", "build", "-p", "pz-net", "--release"]
        self.assertEqual(tree.with_manifest_path(argv, tree.OLD), argv)
        for other in (["python3", "tools/x.py", "cargo"], ["cargo"], ["env", "A=b"], []):
            self.assertEqual(tree.with_manifest_path(other, tree.NEW), other)
        given = ["cargo", "build", "--manifest-path", "elsewhere/Cargo.toml"]
        self.assertEqual(tree.with_manifest_path(given, tree.NEW), given)

    def test_the_choice_comes_from_the_environment_and_is_checked(self):
        self.assertEqual(tree.default_choice({}), "old")
        self.assertEqual(tree.default_choice({"PZR_TREE": "both"}), "both")
        with self.assertRaises(ValueError):
            tree.default_choice({"PZR_TREE": "sideways"})
        self.assertEqual([t.name for t in tree.trees_for("both")], ["old", "new"])
        self.assertEqual([t.name for t in tree.trees_for("new")], ["new"])

    def test_engine_out_is_per_tree_and_the_old_one_is_where_it_always_was(self):
        self.assertEqual(tree.engine_out_dir(Path("/r"), tree.OLD), Path("/r/.local/engine"))
        self.assertEqual(tree.engine_out_dir(Path("/r"), tree.NEW), Path("/r/.local/engine/new"))
        env = tree.environment(Path("/r"), tree.NEW, base={"X": "1"})
        self.assertEqual((env["PZR_TREE"], env["PZR_ENGINE_OUT"], env["X"]), ("new", "/r/.local/engine/new", "1"))
        self.assertEqual(tree.engine_out(Path("/r"), {}), Path("/r/.local/engine"))
        self.assertEqual(tree.engine_out(Path("/r"), {"PZR_ENGINE_OUT": "/x/y"}), Path("/x/y"))


class TreeSchemaTests(FixtureTestCase):
    def parse(self, **kwargs):
        path = self.fx.harness("h", **kwargs)
        return parse_harness(path.parent, __import__("tomllib").loads(path.read_text()))

    def test_a_harness_is_old_tree_only_unless_it_says_otherwise(self):
        harness = self.parse()
        self.assertFalse(harness.tree_aware)
        self.assertEqual(harness.outputs, ())
        self.assertIs(harness.for_tree(tree.NEW), harness)

    def test_tree_aware_outputs_and_new_tree_overrides_are_read(self):
        harness = self.parse(tree_aware=True, crates=["pz-sim"], outputs=["a.txt"],
                             new_table='[runner.new]\ncrates = ["pz-tree-sim"]\noutputs = ["b.txt"]\ntimeout_s = 5\n')
        self.assertTrue(harness.tree_aware)
        on_new = harness.for_tree(tree.NEW)
        self.assertEqual((on_new.crates, on_new.outputs, on_new.timeout_s), (("pz-tree-sim",), ("b.txt",), 5))
        self.assertEqual((harness.for_tree(tree.OLD).crates, harness.for_tree(tree.OLD).outputs), (("pz-sim",), ("a.txt",)))
        self.assertEqual(on_new.probes, harness.probes)

    def test_new_tree_table_errors(self):
        with self.assertRaisesRegex(SchemaError, "needs tree_aware"):
            self.parse(new_table='[runner.new]\ncrates = ["x"]\n')
        with self.assertRaisesRegex(SchemaError, "unknown keys"):
            self.parse(tree_aware=True, new_table='[runner.new]\nbogus = 1\n')
        with self.assertRaisesRegex(SchemaError, "list of non-empty strings"):
            self.parse(tree_aware=True, new_table='[runner.new]\ncrates = [1]\n')


class NewTreeGraphTests(FixtureTestCase):
    def test_shared_crates_of_the_old_tree_join_the_new_graph_with_their_dependencies(self):
        graph = self.fx.new_tree_graph()
        self.assertEqual(graph.workspace, "crates1")
        self.assertEqual(graph.closure(["pz-tree-sim"]), {"pz-tree-sim", "pz-core"})
        self.assertEqual(graph.package_of("crates/core/src/lib.rs"), "pz-core")
        self.assertEqual(graph.package_of("crates1/sim/src/lib.rs"), "pz-tree-sim")

    def test_the_new_tree_key_covers_its_build_files_and_the_shared_crate_but_not_the_old_trees_other_crates(self):
        self.fx.write("crates1/sim/Cargo.toml", "[package]\n")
        self.fx.write("crates1/sim/src/lib.rs", "// n1\n")
        self.fx.write("crates1/Cargo.toml", "[workspace]\n")
        self.fx.write("crates1/Cargo.lock", "n1\n")
        self.fx.harness("h", crates=["pz-tree-sim"], tree_aware=True)
        repo = Repo(self.fx.root, tree=tree.NEW)
        harness = discover(repo.parity_dir)[0]["h"]
        pinned = repo.pinned_build()

        def key():
            return keys.compute_key(repo, harness, self.fx.new_tree_graph(), pinned, None)

        base = key()
        files = set(base.parts["crates"])
        self.assertIn("crates1/Cargo.lock", files)
        self.assertIn("crates/core/src/lib.rs", files)
        self.assertNotIn("Cargo.lock", files)
        self.assertNotIn("crates/sim/src/lib.rs", files)
        self.fx.write("crates1/sim/src/lib.rs", "// n2\n")
        self.assertNotEqual(key().value, base.value)

    def test_changed_files_select_by_the_new_trees_build_files_and_crates(self):
        self.fx.harness("h", crates=["pz-tree-sim"], tree_aware=True)
        harnesses, _ = discover(self.fx.root / "tools" / "parity")
        graph = self.fx.new_tree_graph()
        for path, expected in (("crates1/Cargo.lock", True), ("crates1/sim/src/lib.rs", True), ("crates/core/src/lib.rs", True),
                               ("Cargo.lock", False), ("crates/sim/src/lib.rs", False)):
            self.assertEqual("h" in selection.affected_by(harnesses, [path], graph), expected, path)


class TreeRunTests(FixtureTestCase):
    def state_dirs(self):
        base = self.fx.root / ".local" / "parity-runner"
        return sorted(p.name for p in base.iterdir() if p.is_dir()) if base.exists() else []

    def test_without_the_flag_the_old_tree_runs_alone_and_nothing_of_the_new_tree_appears(self):
        self.fx.harness("h", probes=[self.fx.writer("h", "x")], outputs=["h.txt"], tree_aware=True)
        code, out, _ = self.fx.run_trees("run", "h")
        self.assertEqual(code, 0)
        self.assertNotIn("== tree", out)
        self.assertEqual(self.fx.runs(), ["old:h"])
        self.assertTrue((self.fx.root / ".local/engine/h.txt").is_file())
        self.assertFalse((self.fx.root / ".local/engine/new").exists())
        self.assertEqual(self.state_dirs(), ["logs"])

    def test_the_new_tree_writes_under_its_own_folder_and_keeps_its_own_state(self):
        self.fx.harness("h", probes=[self.fx.writer("h", "x")], outputs=["h.txt"], tree_aware=True)
        code, out, _ = self.fx.run_trees("run", "h", "--tree", "new")
        self.assertEqual((code, self.fx.runs()), (0, ["new:h"]))
        self.assertIn("PASS h", out)
        self.assertTrue((self.fx.root / ".local/engine/new/h.txt").is_file())
        self.assertFalse((self.fx.root / ".local/engine/h.txt").exists())
        self.assertTrue((self.fx.root / ".local/parity-runner/new/state.json").is_file())
        self.assertFalse((self.fx.root / ".local/parity-runner/state.json").exists())
        self.assertIn("SKIP h: up to date", self.fx.run_trees("run", "h", "--tree", "new")[1])

    def test_the_new_trees_overrides_replace_the_shared_fields(self):
        new_probe = self.fx.writer("h_new", "y")
        self.fx.harness("h", probes=[self.fx.writer("h", "x")], tree_aware=True, outputs=["h.txt"],
                        new_table=f"[runner.new]\nprobes = {json.dumps([new_probe])}\noutputs = [\"h_new.txt\"]\n")
        self.fx.run_trees("run", "h", "--tree", "new")
        self.assertEqual(self.fx.runs(), ["new:h_new"])

    def test_a_harness_that_is_not_tree_aware_cannot_be_named_for_the_new_tree_and_is_left_out_otherwise(self):
        self.fx.harness("old_only", tree_aware=False)
        self.fx.harness("aware", tree_aware=True)
        code, _, err = self.fx.run_trees("run", "old_only", "--tree", "new")
        self.assertEqual(code, 2)
        self.assertIn("not tree-aware", err)
        code, out, _ = self.fx.run_trees("run", "--tree", "new")
        self.assertEqual((code, self.fx.runs()), (0, ["aware"]))
        self.assertNotIn("old_only", out)

    def test_both_runs_old_then_new_and_compares_the_output_files(self):
        self.fx.harness("same", probes=[self.fx.writer("same", "x")], outputs=["same.txt"], tree_aware=True)
        self.fx.harness("legacy", probes=[self.fx.writer("legacy", "x")], outputs=["legacy.txt"], tree_aware=False)
        code, out, _ = self.fx.run_trees("run", "--tree", "both")
        self.assertEqual(code, 0, out)
        self.assertLess(out.index("== tree old"), out.index("== tree new"))
        self.assertIn("SAME same (1 files)", out)
        self.assertNotIn("legacy", out.split("== tree new")[1])
        self.assertEqual(sorted(self.fx.runs()), ["new:same", "old:legacy", "old:same"])

    def test_both_fails_and_names_the_file_and_line_when_the_trees_differ(self):
        self.fx.harness("diff", probes=[self.fx.writer("diff", "x", tree_marks=True)], outputs=["diff.txt"], tree_aware=True)
        code, out, _ = self.fx.run_trees("run", "diff", "--tree", "both")
        self.assertEqual(code, 1)
        self.assertIn("DIFFERENT diff: 1 of 1 files differ", out)
        self.assertIn("diff.txt: line 1: old 'xold' / new 'xnew'", out)

    def test_both_says_so_when_a_harness_declares_no_outputs(self):
        self.fx.harness("quiet", tree_aware=True)
        code, out, _ = self.fx.run_trees("run", "quiet", "--tree", "both")
        self.assertEqual(code, 0)
        self.assertIn("NOCOMPARE quiet", out)

    def test_both_with_only_old_tree_names_does_not_run_everything_on_the_new_tree(self):
        self.fx.harness("old_only")
        self.fx.harness("aware", tree_aware=True)
        code, out, _ = self.fx.run_trees("run", "old_only", "--tree", "both")
        self.assertEqual((code, self.fx.runs()), (0, ["old_only"]))
        self.assertIn("NEW-SKIP old_only", out)
        self.assertIn("nothing to run on this tree", out)

    def test_a_failure_on_the_new_tree_fails_the_run_and_the_old_pass_stands(self):
        self.fx.harness("h", tree_aware=True, compare=command(
            "import os,sys; sys.exit(1 if os.environ['PZR_TREE']=='new' else 0)"))
        code, out, _ = self.fx.run_trees("run", "h", "--tree", "both")
        self.assertEqual(code, 1)
        self.assertIn("FAIL h", out)
        self.assertIn("up to date", self.fx.run_trees("status", "h", "--tree", "old")[1])

    def test_the_environment_variable_picks_the_tree(self):
        import os
        self.fx.harness("h", probes=[self.fx.writer("h", "x")], outputs=["h.txt"], tree_aware=True)
        os.environ["PZR_TREE"] = "new"
        try:
            self.fx.run_trees("run", "h")
        finally:
            del os.environ["PZR_TREE"]
        self.assertEqual(self.fx.runs(), ["new:h"])

    def test_list_marks_tree_aware_harnesses_only_when_a_tree_is_chosen(self):
        self.fx.harness("aware", tree_aware=True)
        self.assertNotIn("tree-aware", self.fx.run_trees("list")[1])
        self.assertIn("tree-aware", self.fx.run_trees("list", "--tree", "new")[1])
