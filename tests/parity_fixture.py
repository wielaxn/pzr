"""Fixture for tests/test_parity_runner.py: a throwaway repository with fake crates, harnesses and golden runs."""
import contextlib
import io
import json
import shlex
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPO / "tools"))

from parity_runner import cli  # noqa: E402
from parity_runner.context import Context  # noqa: E402
from parity_runner.crates import CrateGraph  # noqa: E402
from parity_runner.model import load_runner_config  # noqa: E402
from parity_runner.repo import Repo  # noqa: E402
from parity_runner.tree import NEW  # noqa: E402

PYTHON = sys.executable
BUILD = "26221929"
JAR = "feedbeef"


def command(code, *args):
    """A command line string that runs a Python snippet; the snippet reads sys.argv[1:]."""
    return shlex.join([PYTHON, "-c", code, *args])


def toml_list(items):
    return "[" + ", ".join(json.dumps(i) for i in items) + "]"


def metadata_for(root, packages):
    """cargo-metadata-shaped data for {name: (folder, [dependency names])}."""
    return {"packages": [{"name": n, "manifest_path": str(Path(root) / folder / "Cargo.toml"),
                          "dependencies": [{"name": d} for d in deps + ["serde"]]}
                         for n, (folder, deps) in packages.items()]}


class Fixture:
    """A fake repository: crates core <- data <- sim, a lock file, harness folders and golden runs."""

    def __init__(self, tmp):
        self.root = Path(tmp).resolve()
        self.packages = {"pz-core": ("crates/core", []), "pz-data": ("crates/data", ["pz-core"]),
                         "pz-sim": ("crates/sim", ["pz-data"])}
        (self.root / "research-lock.json").write_text(json.dumps(
            {"steam_build_id": BUILD, "jar": {"sha256": JAR}, "game_version_constant": "42.22"}))
        for _, (folder, _deps) in self.packages.items():
            self.write(f"{folder}/Cargo.toml", "[package]\n")
            self.write(f"{folder}/src/lib.rs", "// v1\n")
        self.write("Cargo.toml", "[workspace]\n")
        self.write("Cargo.lock", "v1\n")
        self.runs_log = self.root / "runs.log"

    def write(self, relative, text):
        path = self.root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
        return path

    def graph(self, root=None):
        return CrateGraph.from_metadata(self.root, metadata_for(self.root, self.packages))

    def probe(self, label="probe", fail_first=False):
        """A command that appends a line to runs.log; with fail_first it exits 1 on the first ever call."""
        code = ("import sys,pathlib\nlog=pathlib.Path(sys.argv[1]); n=log.read_text().count(sys.argv[2]) "
                "if log.exists() else 0\nlog.open('a').write(sys.argv[2]+'\\n')\n"
                "sys.exit(1 if sys.argv[3]=='1' and n==0 else 0)")
        return command(code, str(self.runs_log), label, "1" if fail_first else "0")

    def harness(self, name, probes=None, compare=None, crates=(), inputs=(), scenario=None, runs_required=1,
                tier="exact", tree_aware=False, outputs=None, new_table=""):
        oracle = f'[oracle]\nscenario = "{scenario}"\nruns_required = {runs_required}\n' if scenario else ""
        compare = compare or command("import sys; sys.exit(0)")
        aware = "tree_aware = true\n" if tree_aware else ""
        declared = f"outputs = {toml_list(outputs)}\n" if outputs is not None else ""
        text = (f'[harness]\nname = "{name}"\ntier = "{tier}"\n{oracle}[runner]\n'
                f"crates = {toml_list(crates)}\ninputs = {toml_list(inputs)}\n"
                f"probes = {toml_list(probes if probes is not None else [self.probe(name)])}\n"
                f"compare = {json.dumps(compare)}\n{aware}{declared}{new_table}")
        return self.write(f"tools/parity/{name}/scenario.toml", text)

    def writer(self, name, text, tree_marks=False):
        """A probe that writes `text` to <engine out>/<name>.txt and logs the tree it ran for; with `tree_marks` the file
        also holds the tree's name, so the two trees' files differ."""
        code = ("import os,sys,pathlib\nout=pathlib.Path(sys.argv[1])/(sys.argv[2]+'.txt')\nout.parent.mkdir(parents=True,exist_ok=True)\n"
                "out.write_text(sys.argv[3]+(os.environ['PZR_TREE'] if sys.argv[4]=='1' else ''))\n"
                "open(sys.argv[5],'a').write(os.environ['PZR_TREE']+':'+sys.argv[2]+'\\n')")
        return command(code, "{engine_out}", name, text, "1" if tree_marks else "0", str(self.runs_log))

    def new_tree_graph(self):
        """The new tree's crates: its own `pz-tree-sim` and the shared `pz-core` of the old tree, as the runner sees them."""
        shared = CrateGraph.from_metadata(self.root, metadata_for(self.root, {"pz-core": ("crates/core", [])}))
        metadata = metadata_for(self.root, {"pz-tree-sim": ("crates1/sim", ["pz-core"])})
        return CrateGraph.from_metadata(self.root, metadata, shared=shared, workspace="crates1")

    def new_context(self, config=None):
        repo = Repo(self.root, tree=NEW)
        config = config or load_runner_config(repo.parity_dir / "runner.toml")
        return Context(repo, config, load_graph=lambda root: self.new_tree_graph(), find_game=lambda: [])

    def run_trees(self, *argv):
        """Runs the CLI with a context for each tree; returns (exit status, stdout text, stderr text)."""
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = cli.main(list(argv), root=self.root, context=self.context(), contexts={"new": self.new_context()})
        return code, out.getvalue(), err.getvalue()

    def golden_run(self, scenario, run_id, valid=True, build=BUILD, jar=JAR, discarded=False):
        parent = self.root / ".local/golden" / scenario / ("discarded" if discarded else "")
        meta = {"run_id": run_id, "scenario": scenario, "build_id": build, "jar_sha256": jar, "valid": valid}
        self.write(str((parent / run_id / "meta.json").relative_to(self.root)), json.dumps(meta))
        self.write(str((parent / run_id / "snapshots.jsonl").relative_to(self.root)), "{}\n")

    def runs(self):
        return self.runs_log.read_text().split() if self.runs_log.exists() else []

    def context(self, find_game=lambda: [], oracle_argv=None, config=None):
        repo = Repo(self.root)
        config = config or load_runner_config(repo.parity_dir / "runner.toml")
        kwargs = {"oracle_argv": oracle_argv} if oracle_argv else {}
        return Context(repo, config, load_graph=self.graph, find_game=find_game, **kwargs)

    def run(self, *argv, context=None):
        """Runs the CLI; returns (exit status, stdout text)."""
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(io.StringIO()):
            code = cli.main(list(argv), root=self.root, context=context or self.context())
        return code, out.getvalue()
