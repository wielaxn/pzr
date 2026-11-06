"""The workspace crate graph from `cargo metadata`, and the source files of a crate."""
import json
import subprocess
from dataclasses import dataclass
from pathlib import Path

from .hashing import files_under


class CargoError(RuntimeError):
    pass


@dataclass(frozen=True)
class Package:
    name: str
    folder: str                  # repository-relative, POSIX
    depends_on: frozenset        # workspace package names, all dependency kinds (probes use dev-dependencies)


class CrateGraph:
    def __init__(self, root, packages, workspace="."):
        self.root = Path(root)
        self.packages = dict(packages)
        self.workspace = workspace      # the Cargo workspace folder the graph was read from, relative to `root`

    @classmethod
    def from_metadata(cls, root, metadata, shared=None, workspace="."):
        """Builds the graph from the parsed output of `cargo metadata --no-deps`.

        `shared` is the graph of another workspace whose crates this one depends on by path (the new tree's libraries of group A,
        docs/design/ecs.md 12.3a): those crates and what they depend on join the graph, so their files are hashed too."""
        root = Path(root).resolve()
        found = {p["name"]: p for p in metadata["packages"]}
        outside = {} if shared is None else shared.packages
        packages = {}
        for name, entry in found.items():
            folder = Path(entry["manifest_path"]).parent.resolve().relative_to(root).as_posix()
            deps = frozenset(d["name"] for d in entry["dependencies"] if d["name"] in found or d["name"] in outside)
            packages[name] = Package(name, folder, deps)
        if shared is not None:
            wanted = shared.closure(n for p in packages.values() for n in p.depends_on if n not in found)
            packages.update({n: shared.packages[n] for n in wanted if n not in found})
        return cls(root, packages, workspace)

    @staticmethod
    def _metadata(root, workspace):
        command = ["cargo", "metadata", "--format-version", "1", "--no-deps", "--offline"]
        try:
            done = subprocess.run(command, cwd=Path(root) / workspace, capture_output=True, text=True, check=False)
        except OSError as error:
            raise CargoError(f"cannot run cargo: {error}") from error
        if done.returncode != 0:
            raise CargoError(f"cargo metadata failed in {workspace}: {done.stderr.strip()[-400:]}")
        return json.loads(done.stdout)

    @classmethod
    def load(cls, root, workspace="."):
        """Runs cargo metadata offline in the workspace folder (relative to `root`); raises CargoError when cargo is missing or
        fails. The graph's package folders are relative to `root`. For another workspace than the root one, the crates it
        depends on by path in the root workspace are included."""
        graph = cls.from_metadata(root, cls._metadata(root, "."))
        if workspace == ".":
            return graph
        return cls.from_metadata(root, cls._metadata(root, workspace), shared=graph, workspace=workspace)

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
