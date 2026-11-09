"""Self-tests for tools/dashboard.py (`python3 tools/dashboard.py --self-test`). Small inputs written by the test."""
import json
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

import dashboard
import dashboard_page

LEDGER = ("id\tarea\tbehaviour\ttier\tstatus\tspec\tharness\torigin\tnotes\n"
          "a.1\tdata\tone\texact\tverified\ts.md\th\tclean\tn\n"
          "a.2\tdata\ttwo\texact\tspecified\ts.md\th\tclean\tn\n"
          "b.1\tnet\tthree\tfree\tunspecified\t\t\tported\t\n")

ROADMAP = """# Roadmap
## Milestones (adopted)

| Milestone | Done when | Steps |
|---|---|---|
| M1 Look | screenshot within tolerance | 4.2, 8.2a |

## Steps

### Phase 8: Client

| Step | Status | Done when |
|---|---|---|
| 8.2a Screenshot oracle | done | runs |
| 8.4 First slice | in progress (window up) | a window |
| 8.5 Odd | paused (owner) | later |

## Proposed changes

| Step | Status | Done when |
|---|---|---|
| 9.9 Not a step | todo | ignored outside the Steps section |

## Log

- 2026-11-02 (owner): first
- 2026-11-03 (agent): second
"""

PS = """    10     1   5000 python3 tools/oracle/screens.py --accept-tos --run-id rg1
    11    10   4990 /x/jre64/bin/java -cp ./ zombie/network/GameServer -cachedir=/r/pzr/.local/scratch/screens-rg1/server
    12    10   4980 gamescope --backend headless -W 1280 -H 720 -- /r/pzr/.local/scratch/screens-rg1/client/display.txt java
    16    12   4970 /r/pzr/.local/oracle-install/jre64/bin/java -cp ./:./projectzomboid.jar zombie/gameStates/MainScreenState
    13     1  99999 /x/jre64/bin/java -cp ./ zombie/gameStates/MainScreenState -cachedir=/r/pzr/.local/scratch/screens-old/client
    14     1    100 /usr/bin/firefox --new-window
    15     1    100 vim tools/oracle/screens.py
    17     1    100 /usr/sbin/dolphin /home/u/.local/share/Steam/steamapps/common/ProjectZomboid
    18     1    100 /bin/zsh -c python3 tools/oracle/screens.py
"""


class DashboardTests(unittest.TestCase):
    def test_ledger_rows_and_counts_per_area_and_status(self):
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp) / "x.tsv").write_text(LEDGER)
            rows = dashboard.read_ledger(tmp)
        self.assertEqual(len(rows), 3)
        counts = dashboard.ledger_counts(rows)
        self.assertEqual(counts, {"data": {"verified": 1, "specified": 1}, "net": {"unspecified": 1}})

    def test_roadmap_milestones_steps_and_statuses_ignore_other_tables(self):
        road = dashboard.parse_roadmap(ROADMAP)
        self.assertEqual([m["name"] for m in road["milestones"]], ["M1 Look"])
        steps = {s["id"]: s for p in road["phases"] for s in p["steps"]}
        self.assertEqual(sorted(steps), ["8.2a", "8.4", "8.5"])
        self.assertEqual((steps["8.4"]["status"], steps["8.4"]["note"]), ("in progress", "(window up)"))
        self.assertEqual(steps["8.5"]["status"], "paused")
        self.assertEqual(dashboard.roadmap_counts(road), {"done": 1, "in progress": 1, "paused": 1})
        self.assertEqual((road["log_entries"], road["last_log_date"]), (2, "2026-11-03"))

    def test_runner_status_lines_are_parsed(self):
        text = ("data_items  stale: crates changed: a.rs (+7 more)  [last pass 2026-11-03T19:55:02Z]\n"
                "protocol_codec  up to date  [last pass 2026-11-03T19:55:02Z]\n")
        states = dashboard.parse_runner_status(text)
        self.assertEqual(states["protocol_codec"], "up to date")
        self.assertTrue(states["data_items"].startswith("stale: crates changed"))

    def test_processes_are_classified_and_orphans_and_old_ones_flagged(self):
        found = dashboard.project_processes(dashboard.parse_ps(PS), {1}, repo="/r/pzr")
        self.assertEqual({p["pid"]: p["kind"] for p in found}, {10: "tool", 11: "game", 12: "display", 13: "game", 16: "game"})
        flags = {p["pid"]: p["flags"] for p in dashboard.mark_stale(found, 3, dashboard.parse_ps(PS))}
        self.assertEqual(flags, {10: [], 11: [], 12: [], 16: [], 13: ["ORPHAN", "OLD"]})

    def test_lock_naming_a_dead_pid_is_a_warning_and_a_live_one_is_not(self):
        with tempfile.TemporaryDirectory() as tmp:
            dead = subprocess.Popen(["true"])
            dead.wait()
            lock = Path(tmp) / "client.lock"
            lock.write_text(f"screens.py pid {dead.pid} since now\n")
            report = dashboard.lock_report(lock)
            self.assertFalse(report["text_pid_alive"])
            self.assertIn("dead", report["warning"])
            lock.write_text(f"screens.py pid {os.getpid()} since now\n")
            self.assertEqual(dashboard.lock_report(lock)["warning"], "")

    def test_page_is_self_contained_and_escapes_text(self):
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp) / "x.tsv").write_text(LEDGER.replace("one", "<script>alert(1)</script>"))
            rows = dashboard.read_ledger(tmp)
        data = {"generated": "now", "ledger": {"rows": rows, "counts": dashboard.ledger_counts(rows), "status_order": dashboard.LEDGER_STATUS_ORDER},
                "harnesses": [{"name": "h", "tier": "exact", "state": "up to date", "result": "pass", "at": "t", "elapsed_s": 1.0,
                               "retried": False, "golden": "g", "log": "", "detail": "", "pass_at": "t", "key": "abc"}],
                "runner_status_ran": True, "roadmap": dashboard.parse_roadmap(ROADMAP), "roadmap_counts": {"done": 1},
                "imgdiff": [], "crates": [{"dir": "core", "name": "pz-core", "files": 2, "lines": 10}],
                "processes": [], "locks": [], "warnings": ["w"]}
        page = dashboard_page.render(data)
        self.assertNotIn("<script>alert", page)
        self.assertIn("&lt;script&gt;alert(1)", page)
        self.assertNotIn("http://", page)
        self.assertNotIn("https://", page)
        self.assertIn("Warnings", page)
        self.assertIn("pz-core", page)

    def test_crates_are_the_manifest_members_by_layout_group(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            members = ["apps/client", "plugins/simulation/nav", "libs/data", "core"]
            (root / "Cargo.toml").write_text("[workspace]\nmembers = [" + ", ".join(f'"{m}"' for m in members) + "]\n")
            for member in members:
                (root / member / "src").mkdir(parents=True)
                (root / member / "src" / "lib.rs").write_text("fn a() {}\n")
                (root / member / "Cargo.toml").write_text(f'[package]\nname = "pz-{member.split("/")[-1]}"\n')
            (root / "libs" / "unlisted").mkdir()
            (root / "libs" / "unlisted" / "Cargo.toml").write_text('[package]\nname = "pz-unlisted"\n')
            crates = dashboard.crate_line_counts(root)
        self.assertEqual([c["dir"] for c in crates], ["core", "libs/data", "plugins/simulation/nav", "apps/client"])
        self.assertEqual([c["group"] for c in crates], ["core", "libs", "plugins/simulation", "apps"])
        self.assertEqual(crates[2]["name"], "pz-nav")
        self.assertIn("plugins/simulation", dashboard_page.crates_section(crates))

    def test_recent_imgdiff_reports_read_verdicts_newest_first(self):
        with tempfile.TemporaryDirectory() as tmp:
            for index, name in enumerate(("old", "new")):
                folder = Path(tmp) / name
                folder.mkdir()
                verdict = {"id": name, "pass": index == 1, "metrics": {"rmse_percent": 1.5, "ssim": 0.9},
                           "checks": [{"name": "ssim", "pass": index == 1}]}
                (folder / "verdict.json").write_text(json.dumps(verdict))
                os.utime(folder / "verdict.json", (1000 + index, 1000 + index))
            reports = dashboard.recent_imgdiff_reports(tmp)
        self.assertEqual([r["id"] for r in reports], ["new", "old"])
        self.assertEqual(reports[1]["failed"], ["ssim"])
        self.assertEqual(reports[0]["link"], "imgdiff/new/report.html")


def run():
    result = unittest.TextTestRunner(verbosity=1).run(unittest.defaultTestLoader.loadTestsFromTestCase(DashboardTests))
    return 0 if result.wasSuccessful() else 1
