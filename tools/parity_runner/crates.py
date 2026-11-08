"""The workspace crate graph from `cargo metadata`, and the source files of a crate."""
import json
import subprocess
from dataclasses import dataclass
from pathlib import Path

from .hashing import files_under
from .workspace import WORKSPACE


class CargoError(RuntimeError):
    pass


@dataclass(frozen=True)
class Package:
    name: str
    folder: str                  # repository-relative, POSIX
    depends_on: frozenset        # workspace package names, all dependency kinds (probes use dev-dependencies)


class CrateGraph:
    def __init__(self, root, packages):
        self.root = Path(root)
        self.packages = dict(packages)

    @classmethod
    def from_metadata(cls, root, metadata):
        """Builds the graph from the parsed output of `cargo metadata --no-deps`."""
        root = Path(root).resolve()
        found = {p["name"]: p for p in metadata["packages"]}
        packages = {}
        for name, entry in found.items():
            folder = Path(entry["manifest_path"]).parent.resolve().relative_to(root).as_posix()
            deps = frozenset(d["name"] for d in entry["dependencies"] if d["name"] in found)
            packages[name] = Package(name, folder, deps)
        return cls(root, packages)

    @classmethod
    def load(cls, root):
        """Runs cargo metadata offline in the engine workspace; raises CargoError when cargo is missing or fails. The graph's
        package folders are relative to `root`."""
        command = ["cargo", "metadata", "--format-version", "1", "--no-deps", "--offline"]
        try:
            done = subprocess.run(command, cwd=Path(root) / WORKSPACE, capture_output=True, text=True, check=False)
        except OSError as error:
            raise CargoError(f"cannot run cargo: {error}") from error
        if done.returncode != 0:
            raise CargoError(f"cargo metadata failed in {WORKSPACE}: {done.stderr.strip()[-400:]}")
        return cls.from_metadata(root, json.loads(done.stdout))

    def unknown(self, names):
        return sorted(n for n in names if n not in self.packages)

    def closure(self, names):
        """The named packages and every workspace package they depend on, transitively."""
        seen, pending = set(), [n for n in names if n in self.packages]
        while pending:
            name = pending.pop()
            if name not in seen:
                seen.add(name)
                pending.extend(self.packages[name].depends_on)
        return seen

    def package_of(self, relative_path):
        """The package whose folder holds `relative_path` (the deepest match), or None."""
        best = None
        for package in self.packages.values():
            inside = package.folder == "." or relative_path == package.folder \
                or relative_path.startswith(package.folder + "/")
            if inside and (best is None or len(package.folder) > len(best.folder)):
                best = package
        return best.name if best else None

    def source_files(self, name):
        """Every file under the package folder (sources, manifests, examples, tests), as sorted paths."""
        return files_under(self.root / self.packages[name].folder)
